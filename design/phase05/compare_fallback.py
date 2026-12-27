"""Compare production PNGs from two extracted Phase 04 browser workflow artifacts."""
from pathlib import Path
import json
import sys
from PIL import Image, ImageChops

def compare(previous, current):
    def captures(folder):
        return json.loads((folder/'phase04-report.json').read_text())['captures']
    baseline = captures(previous)
    candidate = captures(current)
    assert len(baseline) == 33 and baseline.keys() == candidate.keys()
    results = {}
    for key in sorted(baseline):
        path = key+'-production.png'
        left, right = (Image.open(root/path).convert('RGB') for root in (previous,current))
        assert left.size == right.size
        delta = ImageChops.difference(left,right)
        rgb = delta.split()
        maximum = ImageChops.lighter(ImageChops.lighter(*rgb[:2]),rgb[2])
        results[key] = dict(
            same_geometry=baseline[key]['geometry'][1]==candidate[key]['geometry'][1],
            changed=left.width*left.height-maximum.histogram()[0],
            bounds=delta.getbbox(), max_channel_delta=maximum.getextrema()[1])
    return results

if __name__ == '__main__':
    result = compare(Path(sys.argv[1]), Path(sys.argv[2]))
    print(json.dumps(result,indent=2))
    assert all(x['same_geometry'] and x['max_channel_delta']<=1 for x in result.values())
