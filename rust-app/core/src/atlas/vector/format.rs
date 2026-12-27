//! Write compact point and knot rows without allocating a second document tree.
use serde::Serialize;
use serde_json::ser::Formatter;
use std::io::{Result, Write};
#[derive(Clone, Copy, PartialEq)]
enum Layout {
    Block,
    Inline,
    Entries,
    Ids,
    Holes,
    Coordinates,
}
use Layout::*;
struct Frame {
    mode: Layout,
    n: usize,
}
#[derive(Default)]
struct Writer {
    stack: Vec<Frame>,
    key: String,
    reading_key: bool,
}
impl Writer {
    fn indent<W: Write + ?Sized>(&self, w: &mut W) -> Result<()> {
        w.write_all(b"\n")?;
        for _ in 0..self.stack.len() {
            w.write_all(b"  ")?
        }
        Ok(())
    }
    fn begin<W: Write + ?Sized>(&mut self, w: &mut W, array: bool) -> Result<()> {
        let parent = self.stack.last().map_or(Block, |f| f.mode);
        let mode = match parent {
            Inline | Entries => Inline,
            Holes => Ids,
            _ if array => match self.key.as_str() {
                "outer" => Ids,
                "holes" => Holes,
                "coordinates" => Coordinates,
                "children" | "knots" => Entries,
                "eras" | "roots" | "contours" | "stops" => Block,
                _ => Inline,
            },
            _ => Block,
        };
        if !array && parent == Coordinates {
            self.stack.last_mut().unwrap().mode = Block
        }
        self.key.clear();
        self.stack.push(Frame { mode, n: 0 });
        w.write_all(if array { b"[" } else { b"{" })
    }
    fn end<W: Write + ?Sized>(&mut self, w: &mut W, c: u8) -> Result<()> {
        let f = self.stack.pop().unwrap();
        if f.n > 0 && f.mode != Inline {
            self.indent(w)?
        }
        w.write_all(&[c])
    }
    fn entry<W: Write + ?Sized>(&mut self, w: &mut W, first: bool) -> Result<()> {
        let f = self.stack.last_mut().unwrap();
        if !first {
            w.write_all(b",")?
        }
        let line = match f.mode {
            Inline => false,
            Ids | Coordinates => f.n.is_multiple_of(16),
            _ => true,
        };
        f.n += 1;
        if line {
            self.indent(w)?
        } else if !first {
            w.write_all(b" ")?
        }
        Ok(())
    }
}
impl Formatter for Writer {
    fn begin_object<W: Write + ?Sized>(&mut self, w: &mut W) -> Result<()> {
        self.begin(w, false)
    }
    fn end_object<W: Write + ?Sized>(&mut self, w: &mut W) -> Result<()> {
        self.end(w, b'}')
    }
    fn begin_array<W: Write + ?Sized>(&mut self, w: &mut W) -> Result<()> {
        self.begin(w, true)
    }
    fn end_array<W: Write + ?Sized>(&mut self, w: &mut W) -> Result<()> {
        self.end(w, b']')
    }
    fn begin_array_value<W: Write + ?Sized>(&mut self, w: &mut W, first: bool) -> Result<()> {
        self.entry(w, first)
    }
    fn begin_object_key<W: Write + ?Sized>(&mut self, w: &mut W, first: bool) -> Result<()> {
        self.reading_key = true;
        self.key.clear();
        self.entry(w, first)
    }
    fn begin_object_value<W: Write + ?Sized>(&mut self, w: &mut W) -> Result<()> {
        self.reading_key = false;
        w.write_all(b": ")
    }
    fn write_string_fragment<W: Write + ?Sized>(&mut self, w: &mut W, s: &str) -> Result<()> {
        if self.reading_key {
            self.key.push_str(s)
        }
        w.write_all(s.as_bytes())
    }
}
struct Buffer(Vec<u8>);
impl Write for Buffer {
    fn write(&mut self, b: &[u8]) -> Result<usize> {
        if self.0.len() + b.len() >= super::LIMIT {
            return Err(std::io::Error::other("Atlas v2 exceeds 64 MiB"));
        }
        self.0.extend_from_slice(b);
        Ok(b.len())
    }
    fn flush(&mut self) -> Result<()> {
        Ok(())
    }
}
pub(super) fn encode(map: &super::MapV2) -> super::Result<Vec<u8>> {
    let mut out = Buffer(Vec::new());
    map.serialize(&mut serde_json::Serializer::with_formatter(
        &mut out,
        Writer::default(),
    ))
    .map_err(crate::store::error)?;
    out.0.push(b'\n');
    Ok(out.0)
}
