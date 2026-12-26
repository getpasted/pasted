"""Read one explicitly supplied Pasted agent snapshot without opening a library."""
import argparse
import json
import os
import stat
import sys

MAX_BYTES = 256 * 1024


def unique_object(pairs):
    result = dict(pairs)
    if len(result) != len(pairs):
        raise ValueError
    return result


def read_selection(path):
    if not stat.S_ISREG(os.lstat(path).st_mode):
        raise ValueError
    flags = os.O_RDONLY | getattr(os, "O_NOFOLLOW", 0) | getattr(os, "O_NONBLOCK", 0)
    flags |= getattr(os, "O_BINARY", 0)
    with os.fdopen(os.open(path, flags), "rb") as stream:
        if not stat.S_ISREG(os.fstat(stream.fileno()).st_mode):
            raise ValueError
        data = stream.read(MAX_BYTES + 1)
    if len(data) > MAX_BYTES:
        raise ValueError
    payload = json.loads(data.decode("utf-8"), object_pairs_hook=unique_object)
    if not isinstance(payload, dict) or set(payload) != {"format", "clips"}:
        raise ValueError
    clips = payload["clips"]
    if payload["format"] != "pasted.agent.v1" or not isinstance(clips, list):
        raise ValueError
    if not 1 <= len(clips) <= 100:
        raise ValueError
    if not all(isinstance(clip, str) and clip.strip() for clip in clips):
        raise ValueError
    return clips


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("file")
    parser.add_argument("--find", default="")
    args = parser.parse_args()
    try:
        clips = read_selection(args.file)
    except (OSError, ValueError, RecursionError):
        sys.exit("A valid Pasted agent export is required.")
    query = args.find.casefold()
    print(json.dumps([{"position": i, "text": text}
                      for i, text in enumerate(clips, 1)
                      if query in text.casefold()]))


if __name__ == "__main__":
    main()
