#!/usr/bin/env python3
"""Put the signature of a published Alpine v2 .apk onto its rebuild.

usage: alpine-graft-signature.py <published.apk> <rebuilt.apk> <output.apk>

A v2 .apk is concatenated gzip streams: signature, control, data. Writes the
published package's signature stream followed by the rebuild's control and
data streams, so the output equals the published file exactly when the rebuild
reproduced everything that the signature covers.
"""

import sys
import zlib


def signature_len(path, data):
    d = zlib.decompressobj(zlib.MAX_WBITS | 16)
    head = d.decompress(data)
    # first tar name field: .SIGN.<type>.<key>, or ./PaxHeaders/.SIGN.<type>.<key>
    if not d.eof or b".SIGN." not in head[:100]:
        sys.exit(f"{path}: does not start with a signature stream")
    return len(data) - len(d.unused_data)


def main():
    if len(sys.argv) != 4:
        sys.exit(__doc__)
    published, rebuilt, output = sys.argv[1:]
    with open(published, "rb") as f:
        pub = f.read()
    with open(rebuilt, "rb") as f:
        new = f.read()
    with open(output, "wb") as f:
        f.write(pub[: signature_len(published, pub)])
        f.write(new[signature_len(rebuilt, new) :])


if __name__ == "__main__":
    main()
