"""LF06-010. The approved shell contract is exact. Inner artwork needs review."""
MODULES = ("wiki", "atlas", "vector", "timeline", "calendar", "workspace", "settings", "onboarding")
BOXES = {".titlebar", ".menubar", ".modulebar", ".workbench", ".side.left",
         ".side.right", ".main", ".statusbar", ".module-toolbar", ".stage"}
EXPECTED = {f"{m}-{w}": (w, h) for m in MODULES
            for w, h in ((1440, 900), (1120, 760), (900, 640))}
EXPECTED.update({m + "-1440-concentration": (1440, 900) for m in MODULES})
EXPECTED["wiki-1440-commands"] = (1440, 900)


def verify(report, errors):
    failures = list(errors)
    for tag in set(report) ^ set(EXPECTED):
        failures.append("unexpected or missing state " + tag)
    for tag, row in report.items():
        if "error" in row:
            failures.append(f"{tag} {row['error']}")
            continue
        if (row.get("width"), row.get("height")) != EXPECTED.get(tag):
            failures.append(f"{tag} wrong viewport")
        a, b = row["geometry"]
        for selector in BOXES:
            if selector not in a or selector not in b or a[selector] != b[selector]:
                failures.append(f"{tag} {selector} {a.get(selector)} vs {b.get(selector)}")
    if failures:
        raise AssertionError("\n".join(failures))
    print("LF06-010 passed 33 matched states and 330 shared boxes. Review interiors separately.")


if __name__ == "__main__":
    import copy
    boxes = dict.fromkeys(BOXES, (1, 1, 40, 40))
    full = {k: dict(width=w, height=h, geometry=[boxes.copy(), boxes.copy()])
            for k, (w, h) in EXPECTED.items()}
    for fault in ("shift", "missing", "error"):
        trial = copy.deepcopy(full)
        if fault == "shift":
            trial["wiki-1440"]["geometry"][1][".main"] = (2, 1, 40, 40)
        if fault == "missing":
            trial.pop("wiki-1440-commands")
        try:
            verify(trial, ["script failure"] if fault == "error" else [])
        except AssertionError:
            continue
        raise AssertionError("failed to reject " + fault)
    print("LF06-010 rejected one-pixel drift, missing capture and runtime error")
