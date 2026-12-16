"""Exit 0 if URL answers with the expected HTTP status. Usage: check_endpoint.py <url> [status=200]"""
import sys
import urllib.error
import urllib.request


def status_of(url, timeout=5):
    try:
        with urllib.request.urlopen(url, timeout=timeout) as r:
            return r.status
    except urllib.error.HTTPError as e:
        return e.code
    except (urllib.error.URLError, OSError):
        return None


def main(argv):
    if not argv:
        print(__doc__)
        return 2
    want = int(argv[1]) if len(argv) > 1 else 200
    got = status_of(argv[0])
    print(f"{argv[0]}: got {got}, want {want}")
    return 0 if got == want else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
