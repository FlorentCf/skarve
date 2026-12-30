"""Bind the source review to the six former pointer advances and check offset arithmetic."""
from hashlib import sha256
from pathlib import Path
import re
import subprocess

from revision import BASE,HERE,PARENT,SHA


def git(*args):
    return subprocess.check_output(["git",*args],cwd=HERE)


def require(ok, reason):
    if not ok:
        raise ValueError(reason)


def review():
    filename = "src/typed_reduce.rs"
    require(git("diff","--name-only",PARENT,SHA).decode().splitlines()==[filename],"Unexpected engine change")
    require(git("rev-list","--parents","-1",SHA).decode().split()==[SHA,PARENT],"Unexpected parent")
    def extract(obj):
        raw = git("show",obj+":"+filename)
        body = raw.decode()
        core = body.split("fn reduce_u8_strided_spans_nomask<")[1].split(
            "fn reduce_f32_strided_spans_portable_nomask<")[0]
        return raw,body,core
    _,_,old = extract(PARENT)
    raw,body,core = extract(SHA)
    require(old.count("p = unsafe { p.add(stride * 4) };")==3 and
            old.count("p = unsafe { p.add(stride) };")==3,"Wrong former loops")
    require("p.add(" not in core and "base.add(first_off)" not in core and
            core.count("let mut off = first_off;")==3 and
            core.count("off = off.wrapping_add(stride * 4);")==3 and
            core.count("off = off.wrapping_add(stride);")==3 and
            core.count("last_off < samples.len() && first_off <= last_off")==2 and
            "last_off.checked_add(4).is_some_and(|e| e <= samples.len()) && first_off <= last_off" in core,
            "Cursor implementation changed")
    reads = re.findall(r"base\.add\(([^)]+)\)",re.sub(r"//.*","",core))
    require(reads==["off","off + stride","off + stride * 2","off + stride * 3","off"]*3,
            "Unexpected address formation")
    tests = body.split("fn strided_u8_and_f32_span_reducers_match_reference_exactly()")[1]
    require(all(t in tests for t in (
            "last_row_four_sample_group_to_end","last_row_scalar_tail_to_end",
            "width * height * 5]","width * height * 7 * 4]","for band in 0..5","for band in 0..7")),
            "Missing tight-buffer regression test")
    # Check every nonempty span ending on the last pixel of these row lengths.
    # This is an independent integer model. The compiled code is tested by CI and public controls.
    spans = samples = trailing = 0
    for width,height in [(37,19),(128,128),(384,384),(647,389)]:
        for bands,unit in [(5,1),(7,4)]:
            stride = bands*unit
            length = width*height*stride
            for band in range(bands):
                for n in range(1,width+1):
                    first = (width*height-n)*stride+band*unit
                    last = (width*height-1)*stride+band*unit
                    require(0<=first<=last and last+unit<=length,"Read bounds")
                    off = first
                    remaining = n
                    while remaining>=4:
                        require(off+3*stride<=last,"Group exceeds the last read")
                        off += 4*stride
                        remaining -= 4
                    while remaining:
                        require(off<=last,"Tail exceeds the last read")
                        off += stride
                        remaining -= 1
                    require(off==last+stride and off==length+band*unit,"Inconsistent terminal offset")
                    spans += 1
                    samples += n
                    trailing += off>length
    return dict(status="resolved",comment=8226600237,path=filename,digest=sha256(raw).hexdigest(),
                advances_removed=6,read_sites=len(reads),spans=spans,samples=samples,
                old_offsets_beyond_one_past=trailing)


if __name__=="__main__":
    print(review())
