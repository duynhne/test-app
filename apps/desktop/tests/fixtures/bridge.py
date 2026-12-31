"""Test double for the macOS processes. Reads synthetic speech only."""
import json
import os
import pathlib
import struct
import sys

action = sys.argv[1]
if action == "list":
    print(json.dumps([{"pid":2147483646,"bundle":"test.fake","name":"Synthetic"}]))
elif action == "picker-protocol":
    print("single-app-v1")
elif action == "pick-audio":
    assert sys.argv[2:] == ["2147483646","test.fake"]
    pcm = pathlib.Path(os.environ["LOI_MODELS"],"hello.pcm").read_bytes()
    for (sample,) in struct.iter_unpack("<h", pcm):
        sys.stdout.buffer.write(struct.pack("<f",sample / 32768))
    sys.stdout.buffer.write(bytes(320*4*10))
elif action == "translate":
    for line in sys.stdin:
        assert json.loads(line)
        print(json.dumps("Dịch thử"), flush=True)
else:
    raise SystemExit(2)
