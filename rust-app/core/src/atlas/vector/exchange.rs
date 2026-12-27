//! SVG is an untrusted interchange stream. No source markup crosses IPC.
use super::*;
use crate::atlas::storage::new_id;
use path::{compose, map, Matrix};
use quick_xml::{events::Event, Reader};
use std::{fmt::Write, time::Instant};
use svgtypes::{SimplePathSegment as S, TransformListToken as T};
type Attr = Table<String, String>;
const MAX: usize = 16 * 1024 * 1024;
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn number(s: &str) -> Result<f64> {
    if s.len() > 64 {
        return Err("Numeric token too long".into());
    }
    s.parse::<f64>()
        .ok()
        .filter(|n| n.is_finite())
        .ok_or("Invalid SVG number".into())
}
fn nums(s: &str, cap: usize) -> Result<Vec<f64>> {
    let values = svgtypes::NumberListParser::from(s)
        .take(cap + 1)
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(err)?;
    if values.len() > cap || values.iter().any(|v| !v.is_finite()) {
        return Err("Invalid numeric list or budget exceeded".into());
    }
    Ok(values)
}
fn color(c: &str) -> Result<String> {
    let h = c.strip_prefix('#').ok_or("Use hex colors")?;
    if !matches!(h.len(), 3 | 6) || !h.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("Invalid color".into());
    }
    Ok(if h.len() == 3 {
        format!("#{}", h.chars().flat_map(|c| [c, c]).collect::<String>())
    } else {
        c.into()
    })
}
fn transform(s: &str) -> Result<Matrix> {
    let mut m = path::IDENTITY;
    for (i, t) in svgtypes::TransformListParser::from(s).enumerate() {
        if i >= 32 {
            return Err("Too many transforms".into());
        }
        m = compose(
            m,
            match t.map_err(err)? {
                T::Matrix { a, b, c, d, e, f } => [a, b, c, d, e, f],
                T::Translate { tx, ty } => [1., 0., 0., 1., tx, ty],
                T::Rotate { angle } => path::transform([0.; 2], [0.; 2], angle, [1.; 2]),
                T::Scale { sx, sy } => [sx, 0., 0., sy, 0., 0.],
                T::SkewX { angle } => [1., 0., angle.to_radians().tan(), 1., 0., 0.],
                T::SkewY { angle } => [1., angle.to_radians().tan(), 0., 1., 0., 0.],
            },
        );
        path::inverse(m)?;
    }
    Ok(m)
}
fn viewport(a: &Attr, size: Raster) -> Result<Matrix> {
    if a.get("xmlns").map(String::as_str) != Some("http://www.w3.org/2000/svg") {
        return Err("SVG namespace required".into());
    }
    let pair = match (a.get("width"), a.get("height")) {
        (Some(w), Some(h)) => Some((
            number(w.strip_suffix("px").unwrap_or(w))?,
            number(h.strip_suffix("px").unwrap_or(h))?,
        )),
        (None, None) => None,
        _ => return Err("Provide width and height together".into()),
    };
    let [x, y, w, h] = if let Some(v) = a.get("viewBox") {
        <[f64; 4]>::try_from(nums(v, 4)?).map_err(|_| "Invalid viewBox")?
    } else {
        let (w, h) = pair.ok_or("Missing viewport")?;
        [0., 0., w, h]
    };
    let (u, v) = pair.unwrap_or((w, h));
    if w.min(h).min(u).min(v) <= 0. {
        return Err("Empty viewport".into());
    }
    let (a, b) = match a.get("preserveAspectRatio").map(String::as_str) {
        Some("none") => (u / w, v / h),
        None | Some("xMidYMid meet") | Some("xMidYMid") => {
            let s = (u / w).min(v / h);
            (s, s)
        }
        _ => return Err("Unsupported aspect ratio".into()),
    };
    let fit = (size.width as f64 / u).min(size.height as f64 / v);
    let (a, b) = (a * fit, b * fit);
    Ok([
        a,
        0.,
        0.,
        b,
        (size.width as f64 - w * a) / 2. - x * a,
        (size.height as f64 - h * b) / 2. - y * b,
    ])
}
fn curves(d: &str, budget: &mut usize) -> Result<Vec<Contour>> {
    if d.contains(['a', 'A']) {
        return Err("Convert arcs to cubic curves".into());
    }
    let mut paths = vec![];
    for token in svgtypes::SimplifyingPathParser::from(d) {
        *budget = budget.checked_sub(1).ok_or("Too many path commands")?;
        let s = token.map_err(err)?;
        if let S::MoveTo { x, y } = s {
            paths.push(Contour::line(vec![[x, y]], false));
            continue;
        }
        let c = paths.last_mut().ok_or("Expected moveto")?;
        let prev = c.knots.last_mut().ok_or("No start point")?;
        let cubic = match s {
            S::ClosePath => {
                c.closed = true;
                if c.knots.len() > 1 && c.knots.first() == c.knots.last() {
                    c.knots.pop();
                } else if c.knots.len() > 1 && c.knots[0].p == c.knots.last().unwrap().p {
                    c.knots[0].incoming = c.knots.pop().unwrap().incoming
                }
                continue;
            }
            S::LineTo { x, y } => {
                c.knots.push(Knot::corner([x, y]));
                continue;
            }
            S::CurveTo {
                x1,
                y1,
                x2,
                y2,
                x,
                y,
            } => ([x1, y1], [x2, y2], [x, y]),
            S::Quadratic { x1, y1, x, y } => (
                path::interpolate(prev.p, [x1, y1], 2. / 3.),
                path::interpolate([x, y], [x1, y1], 2. / 3.),
                [x, y],
            ),
            _ => unreachable!(),
        };
        prev.outgoing = Some(cubic.0);
        c.knots.push(Knot {
            p: cubic.2,
            incoming: Some(cubic.1),
            outgoing: None,
        })
    }
    Ok(paths)
}
#[derive(Default)]
struct Frame {
    tag: String,
    a: Attr,
    style: Attr,
    m: Matrix,
    text: String,
    title: Option<String>,
    stops: Vec<Stop>,
}
impl Frame {
    fn required(&self, k: &str) -> Result<&str> {
        self.a
            .get(k)
            .map(String::as_str)
            .ok_or_else(|| format!("Missing {k}"))
    }
    fn n(&self, k: &str) -> Result<f64> {
        number(self.required(k)?)
    }
    fn opt(&self, k: &str) -> Result<f64> {
        self.a.get(k).map_or(Ok(0.), |x| number(x))
    }
    fn prop<'a>(&'a self, k: &str, d: &'a str) -> &'a str {
        self.style.get(k).map(String::as_str).unwrap_or(d)
    }
    fn similarity(&self) -> Result<f64> {
        let [a, b, c, d, _, _] = self.m;
        let f = a.hypot(b);
        if (f - c.hypot(d)).abs() > f * 1e-10 || (a * c + b * d).abs() > f * f * 1e-10 {
            return Err("Nonuniform stroke, gradient or text transform".into());
        }
        Ok(f)
    }
    fn geometry(&self, budget: &mut usize) -> Result<Art> {
        let mut r = match self.tag.as_str() {
            "path" => curves(self.required("d")?, budget)?,
            "circle" | "ellipse" => {
                let (rx, ry) = if self.tag == "circle" {
                    let r = self.n("r")?;
                    (r, r)
                } else {
                    (self.n("rx")?, self.n("ry")?)
                };
                if rx.min(ry) <= 0. {
                    return Err("Nonpositive ellipse radius".into());
                }
                vec![Contour::ellipse(
                    [self.opt("cx")?, self.opt("cy")?],
                    [rx, ry],
                )]
            }
            "rect" => {
                let (x, y, w, h) = (
                    self.opt("x")?,
                    self.opt("y")?,
                    self.n("width")?,
                    self.n("height")?,
                );
                if w.min(h) <= 0. {
                    return Err("Nonpositive rectangle".into());
                }
                vec![Contour::line(
                    vec![[x, y], [x + w, y], [x + w, y + h], [x, y + h]],
                    true,
                )]
            }
            "polygon" | "polyline" => {
                let v = nums(self.required("points")?, *budget * 2)?;
                if v.len() % 2 != 0 {
                    return Err("Missing coordinate".into());
                }
                vec![Contour::line(
                    v.as_chunks::<2>().0.to_vec(),
                    self.tag == "polygon",
                )]
            }
            "line" => vec![Contour::line(
                vec![
                    [self.opt("x1")?, self.opt("y1")?],
                    [self.opt("x2")?, self.opt("y2")?],
                ],
                false,
            )],
            "text" => {
                self.similarity()?;
                if self.text.contains(['\u{061c}', '\u{200e}', '\u{200f}'])
                    || self
                        .text
                        .chars()
                        .any(|c| matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}'))
                {
                    return Err("Text direction overrides are unsupported".into());
                }
                let [a, b, c, d, _, _] = self.m;
                if a * d - b * c <= 0. {
                    return Err("Mirrored text".into());
                }
                return Ok(Art::Text {
                    anchor: map(self.m, [self.opt("x")?, self.opt("y")?]),
                    value: self.text.split_whitespace().collect::<Vec<_>>().join(" "),
                    degrees: b.atan2(a).to_degrees(),
                });
            }
            _ => return Err(format!("Unsupported {}", self.tag)),
        };
        if self.tag != "path" {
            *budget = budget.checked_sub(r[0].knots.len()).ok_or("Point budget")?
        }
        for k in r.iter_mut().flat_map(|c| &mut c.knots) {
            k.p = map(self.m, k.p);
            k.incoming = k.incoming.map(|p| map(self.m, p));
            k.outgoing = k.outgoing.map(|p| map(self.m, p))
        }
        Ok(Art::Path {
            contours: r,
            rule: self.prop("fill-rule", "nonzero").into(),
        })
    }
    fn paint(&self, value: &str, grad: &Table<String, Paint>) -> Result<Paint> {
        if value == "none" {
            return Ok(Paint::None);
        }
        if let Some(k) = value
            .strip_prefix("url(#")
            .and_then(|v| v.strip_suffix(')'))
        {
            let f = self.similarity()?;
            return Ok(match grad.get(k).ok_or("Missing local gradient")? {
                Paint::Linear { start, end, stops } => Paint::Linear {
                    start: map(self.m, *start),
                    end: map(self.m, *end),
                    stops: stops.clone(),
                },
                Paint::Radial {
                    center,
                    radius,
                    stops,
                } => Paint::Radial {
                    center: map(self.m, *center),
                    radius: radius * f,
                    stops: stops.clone(),
                },
                _ => unreachable!(),
            });
        }
        Ok(Paint::solid(&color(value)?))
    }
    fn ink(&self, g: &Table<String, Paint>) -> Result<Ink> {
        let stroke = self.paint(self.prop("stroke", "none"), g)?;
        let f = if stroke != Paint::None || self.tag == "text" {
            self.similarity()?
        } else {
            1.
        };
        let mut dash = match self.prop("stroke-dasharray", "none") {
            "none" => vec![],
            s => nums(s, 32)?,
        };
        if dash.len() % 2 == 1 {
            dash.extend_from_within(..)
        }
        dash.iter_mut().for_each(|d| *d *= f);
        Ok(Ink {
            name: "SVG".into(),
            stroke,
            fill: self.paint(self.prop("fill", "#000"), g)?,
            dash,
            offset: f * number(self.prop("stroke-dashoffset", "0"))?,
            units: "map".into(),
            width: f * number(self.prop("stroke-width", "1"))?,
            cap: self.prop("stroke-linecap", "butt").into(),
            join: self.prop("stroke-linejoin", "miter").into(),
            fill_alpha: number(self.prop("fill-opacity", "1"))?,
            stroke_alpha: number(self.prop("stroke-opacity", "1"))?,
            font: self.prop("font-family", "sans-serif").into(),
            font_size: f * number(self.prop("font-size", "16"))?,
            ..Ink::default()
        })
    }
}
const STYLE:&str="fill stroke fill-rule fill-opacity stroke-opacity stroke-width stroke-dasharray stroke-dashoffset stroke-linecap stroke-linejoin font-size font-family";
fn start(
    e: quick_xml::events::BytesStart<'_>,
    parent: Option<&Frame>,
    size: Raster,
    ids: &mut Set<String>,
) -> Result<Frame> {
    let tag = e.name().as_ref().to_owned();
    if tag.len() > 1024 {
        return Err("Long element name".into());
    }
    let p = parent.map_or("", |f| f.tag.as_str());
    let allowed = match (p, tag.as_str()) {
        ("", "svg") => "xmlns viewBox width height preserveAspectRatio",
        ("svg" | "g", "defs" | "g") => "",
        ("svg" | "g", "path") => "d",
        ("svg" | "g", "polyline" | "polygon") => "points",
        ("svg" | "g", "line") => "x1 x2 y1 y2",
        ("svg" | "g", "circle") => "cx cy r",
        ("svg" | "g", "ellipse") => "cx cy rx ry",
        (
            "svg" | "g" | "rect" | "circle" | "ellipse" | "text" | "path" | "polygon" | "polyline"
            | "line",
            "title" | "desc",
        ) => "",
        ("svg" | "g", "rect") => "x y width height",
        ("svg" | "g", "text") => "x y",
        ("defs", "linearGradient") => "gradientUnits x1 x2 y1 y2 spreadMethod",
        ("defs", "radialGradient") => "gradientUnits cx cy r spreadMethod",
        ("linearGradient" | "radialGradient", "stop") => "offset stop-color stop-opacity",
        _ => {
            return Err(format!(
                "Unsupported SVG element or nesting: {tag}. Convert to simple paths."
            ))
        }
    };
    let visual = matches!(p, "svg" | "g") && !matches!(tag.as_str(), "defs" | "title" | "desc")
        || tag == "svg";
    let mut f = Frame {
        tag,
        style: parent.map(|p| p.style.clone()).unwrap_or_default(),
        ..Default::default()
    };
    for (n, a) in e.attributes().enumerate() {
        let a = a.map_err(err)?;
        let k = a.key.as_ref();
        if n >= 48
            || k.len() > 1024
            || a.value.len()
                > if matches!(k, "points" | "d") {
                    8 * 1024 * 1024
                } else {
                    4096
                }
        {
            return Err("Attribute budget exceeded".into());
        }
        let v = a
            .normalized_value(quick_xml::XmlVersion::Implicit1_0)
            .map_err(err)?
            .into_owned();
        if v.contains("url(") && !(k == "fill" && v.starts_with("url(#") && v.ends_with(')')) {
            return Err("Resource references forbidden".into());
        }
        if k == "id"
            && (v.is_empty()
                || v.len() > 128
                || !v
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"_-.".contains(&b))
                || !ids.insert(v.clone()))
        {
            return Err("Invalid or duplicate ID".into());
        }
        if !matches!(k, "id" | "xmlns")
            && v.split(|c: char| !c.is_ascii_digit() && !matches!(c, '.' | 'e' | 'E' | '-' | '+'))
                .any(|n| n.len() > 64)
        {
            return Err("Long SVG token".into());
        }
        if p.is_empty()
            && ((k == "version" && matches!(v.as_str(), "1.0" | "1.1" | "2.0"))
                || (k == "xmlns:svg" && v == "http://www.w3.org/2000/svg"))
        {
            continue;
        }
        if visual && k == "stroke-miterlimit" {
            if number(&v)? != 4. {
                return Err("Only the SVG default miter limit of four is supported".into());
            }
        } else if visual && STYLE.split_whitespace().any(|name| name == k) {
            if v.len() > 512 {
                return Err("Style too long".into());
            }
            f.style.insert(k.into(), v);
        } else if k == "id"
            || allowed.split_whitespace().any(|name| name == k)
            || visual && matches!(k, "transform" | "opacity")
        {
            f.a.insert(k.into(), v);
        } else {
            return Err(format!("Unsupported or unsafe SVG attribute: {k}"));
        }
    }
    let base = if let Some(p) = parent {
        p.m
    } else {
        viewport(&f.a, size)?
    };
    f.m = compose(
        base,
        transform(f.a.get("transform").map_or("", String::as_str))?,
    );
    path::inverse(f.m)?;
    if matches!(f.tag.as_str(), "g" | "svg") && f.a.contains_key("opacity") && f.n("opacity")? != 1.
    {
        return Err("Group opacity cannot be flattened".into());
    }
    Ok(f)
}
pub fn import(doc: &MapV2, era: &str, source: &str) -> Result<(MapV2, Vec<String>)> {
    decode(doc, era, source, false)
}
pub(crate) fn review(doc: &MapV2, era: &str, source: &str) -> Result<(MapV2, Vec<String>)> {
    decode(doc, era, source, true)
}
fn decode(doc: &MapV2, era: &str, source: &str, review: bool) -> Result<(MapV2, Vec<String>)> {
    if source.len() > MAX
        || source.chars().any(|c| {
            matches!(c, '\u{fffe}' | '\u{ffff}') || c < ' ' && !matches!(c, '\n' | '\r' | '\t')
        })
    {
        return Err("SVG encoding or size limit".into());
    }
    let start_time = Instant::now();
    let mut xml = Reader::from_str(source);
    xml.config_mut().expand_empty_elements = true;
    xml.config_mut().check_comments = true;
    let mut stack: Vec<Frame> = vec![];
    let mut defs = Table::new();
    let mut shapes = vec![];
    let mut ids = Set::new();
    let (mut count, mut text, mut remaining, mut scratch) = (0, 0, 500000, 0usize);
    loop {
        if start_time.elapsed().as_secs() >= 15 {
            return Err("SVG time limit".into());
        }
        match xml.read_event().map_err(err)?{
 Event::Eof=>break,
 Event::Decl(d) if count==0&&source.starts_with("<?xml ")&&d.version().map_err(err)?.as_ref()=="1.0"&&d.encoding().is_none_or(|v|v.is_ok_and(|s|s.eq_ignore_ascii_case("utf-8")))=>{},
 Event::Comment(c) if review=>{text+=c.len();},
 Event::Start(e)=>{
 if count>0&&stack.is_empty()||count>=100000||stack.len()>=32{return Err("Extra root or SVG structure limit".into())}
 count+=1;let f=start(e,stack.last(),doc.extent,&mut ids).map_err(|e|format!("Byte {}: {e}",xml.buffer_position()))?;if !review && matches!(f.tag.as_str(),"circle"|"ellipse"|"desc"){return Err("Use review mode for ellipse approximation or descriptions".into())}
 stack.push(f);
 },
 Event::Text(t)=>{text+=t.len();if let Some(f)=stack.last_mut().filter(|f|matches!(f.tag.as_str(),"text"|"title"|"desc")){f.text.push_str(&t)}else if !t.trim().is_empty(){return Err("Unexpected SVG text".into())}},
 Event::GeneralRef(r)=>{let f=stack.last_mut().filter(|f|matches!(f.tag.as_str(),"text"|"title"|"desc")).ok_or("Unexpected entity")?;text+=r.len()+2;let s=format!("&{};",&*r);f.text.push_str(&quick_xml::escape::unescape(&s).map_err(err)?)},
 Event::End(_)=>{
 let mut f=stack.pop().ok_or("Unbalanced SVG")?;
 match f.tag.as_str(){
 "title"=>{
 let parent=stack.last_mut().ok_or("Unexpected title")?;
 let title=f.text.split_whitespace().collect::<Vec<_>>().join(" ");
 if !label(&title)||parent.title.replace(title).is_some(){return Err("Invalid or duplicate title".into())}
 },
 "desc"=>{},
 "svg"|"g"|"defs"=>{if !review && f.title.is_some(){return Err("Use review mode to flatten container titles".into())}},
 "stop"=>{let stops=&mut stack.last_mut().unwrap().stops;if stops.len()>=16{return Err("Gradient stop limit".into())}
 stops.push(Stop{at:f.n("offset")?,color:color(f.required("stop-color")?)?,alpha:f.a.get("stop-opacity").map_or(Ok(1.),|s|number(s))?})},
 "linearGradient"|"radialGradient"=>{
 if defs.len()>=4096||f.required("gradientUnits")?!="userSpaceOnUse"||f.a.get("spreadMethod").is_some_and(|v|v!="pad"){return Err("Use userSpaceOnUse pad gradients".into())}
 let id=f.required("id")?.into();
 let paint=if f.tag=="linearGradient"{Paint::Linear{start:[f.n("x1")?,f.n("y1")?],end:[f.n("x2")?,f.n("y2")?],stops:f.stops}}else{Paint::Radial{center:[f.n("cx")?,f.n("cy")?],radius:f.n("r")?,stops:f.stops}};
 defs.insert(id,paint);},
 _=>{
 if shapes.len()>=50000{return Err("Too many SVG objects".into())}
 scratch+=1200+f.style.values().map(String::len).sum::<usize>();if scratch>96*1024*1024{return Err("Style expansion budget".into())}
 let art=f.geometry(&mut remaining)?;
 let alpha=f.a.get("opacity").map_or(Ok(1.),|s|number(s))?;
 f.a.clear();f.text.clear();shapes.push((f,art,alpha))
 }
 }
 },
 _=>return Err("Unsupported XML construct. Remove DTD, comments, instructions or embedded content.".into())
 }
        if text > 1048576 {
            return Err("SVG text budget".into());
        }
    }
    if !stack.is_empty() || shapes.is_empty() {
        return Err("Incomplete or empty SVG".into());
    }
    let mut next = doc.clone();
    let sheet = next
        .eras
        .iter_mut()
        .find(|e| e.id == era)
        .ok_or("Missing era")?;
    let layer = new_id();
    let mut container = Container::new("Imported SVG".into());
    let mut created = vec![];
    let mut styles = Table::new();
    for (f, art, alpha) in shapes {
        let ink = f.ink(&defs)?;
        let style = styles
            .entry(serde_json::to_string(&ink).map_err(err)?)
            .or_insert_with(|| {
                let key = new_id();
                sheet.styles.insert(key.clone(), ink);
                key
            });
        let mut item = Item::art(
            f.title
                .unwrap_or_else(|| format!("SVG {}", created.len() + 1)),
            art,
            Some(style.clone()),
        );
        item.opacity = alpha;
        let id = new_id();
        sheet.items.insert(id.clone(), item);
        container.children.push(Child::new("item", &id));
        created.push(id);
    }
    sheet.layers.insert(layer.clone(), container);
    sheet.roots.push(layer);
    next.validate()?;
    Ok((next, created))
}
fn path_data(c: &Contour, out: &mut String) {
    let [x, y] = c.knots[0].p;
    write!(out, "M{x} {y}").unwrap();
    for i in 1..c.knots.len() + usize::from(c.closed) {
        let a = &c.knots[i - 1];
        let b = &c.knots[i % c.knots.len()];
        let [x, y] = b.p;
        if a.outgoing.is_some() || b.incoming.is_some() {
            let [u, v] = a.outgoing.unwrap_or(a.p);
            let [p, q] = b.incoming.unwrap_or(b.p);
            write!(out, "C{u} {v} {p} {q} {x} {y}").unwrap()
        } else if i < c.knots.len() {
            write!(out, "L{x} {y}").unwrap()
        }
    }
    if c.closed {
        out.push('Z')
    }
}
fn paint_xml(p: &Paint, k: usize, out: &mut String) -> Result<String> {
    let (name,attrs,stops)=match p{
 Paint::None=>return Ok("none".into()),Paint::Solid{color}=>return Ok(color.clone()),
 Paint::Linear{start:[x,y],end:[u,v],stops}=>("linearGradient",format!(r#"x1="{x}" y1="{y}" x2="{u}" y2="{v}""#),stops),
 Paint::Radial{center:[x,y],radius,stops}=>("radialGradient",format!(r#"cx="{x}" cy="{y}" r="{radius}""#),stops),
 _=>return Err("Hatch and texture fills are outside the strict exchange profile. Hide them or choose solid paint.".into())};
    write!(
        out,
        r#"<defs><{name} id="p{k}" gradientUnits="userSpaceOnUse" {attrs}>"#
    )
    .unwrap();
    for Stop { color, at, alpha } in stops {
        write!(
            out,
            r#"<stop offset="{at}" stop-color="{color}" stop-opacity="{alpha}"/>"#
        )
        .unwrap()
    }
    write!(out, "</{name}></defs>").unwrap();
    Ok(format!("url(#p{k})"))
}
/// One CSS pixel per unit. No metadata, generated feature labels or raster bytes.
pub fn export(doc: &MapV2, era: &str) -> Result<String> {
    doc.validate()?;
    let e = doc.sheet(era)?;
    let Raster {
        width: w,
        height: h,
    } = doc.extent;
    let mut out = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}">"#
    );
    for (k, row) in e.order()?.into_iter().filter(|r| r.visible).enumerate() {
        let i = &e.items[row.id];
        let s = &e.styles[i
            .style
            .as_ref()
            .ok_or("Hide raster references before exporting vector artwork")?];
        let fill = paint_xml(&s.fill, k, &mut out)?;
        let stroke = paint_xml(&s.stroke, k, &mut out)?;
        let dash = if s.dash.is_empty() {
            "none".into()
        } else {
            s.dash
                .iter()
                .map(f64::to_string)
                .collect::<Vec<_>>()
                .join(" ")
        };
        let attrs = format!(
            r#"fill="{fill}" stroke="{stroke}" fill-opacity="{}" stroke-opacity="{}" stroke-width="{}" stroke-linecap="{}" stroke-linejoin="{}" stroke-dasharray="{dash}" stroke-dashoffset="{}" opacity="{}""#,
            s.fill_alpha, s.stroke_alpha, s.width, s.cap, s.join, s.offset, i.opacity
        );
        if let Geometry::Art(Art::Text {
            anchor: [x, y],
            value,
            degrees,
        }) = &i.geometry
        {
            if value.split_whitespace().collect::<Vec<_>>().join(" ") != *value {
                return Err("Normalize label whitespace first".into());
            }
            write!(out,r#"<text {attrs} transform="translate({x} {y}) rotate({degrees})" font-family="{}" font-size="{}">{}</text>"#,s.font,s.font_size,quick_xml::escape::escape(value.as_str())).unwrap();
        } else {
            let rule = if let Geometry::Art(Art::Path { rule, .. }) = &i.geometry {
                rule.as_str()
            } else {
                "evenodd"
            };
            write!(out, r#"<path {attrs} fill-rule="{rule}" d=""#).unwrap();
            for c in outline(e, i, 1.) {
                path_data(&c, &mut out)
            }
            out.push_str("\"/>")
        }
        if out.len() > MAX {
            return Err("Exceeds reimport limit".into());
        }
    }
    out.push_str("</svg>");
    let blank = MapV2::blank(new_id(), "Verify".into(), doc.extent);
    import(&blank, "present", &out).map_err(|v| format!("Reimport check failed: {v}"))?;
    Ok(out)
}
