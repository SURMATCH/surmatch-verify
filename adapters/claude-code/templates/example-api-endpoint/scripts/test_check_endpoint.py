import io
import threading
import unittest
from contextlib import redirect_stdout
from http.server import BaseHTTPRequestHandler, HTTPServer

import check_endpoint as ce


class H(BaseHTTPRequestHandler):
    def do_GET(self):
        self.send_response(200 if self.path == "/health" else 404)
        self.end_headers()

    def log_message(self, *a):
        pass


class CheckEndpointTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.srv = HTTPServer(("127.0.0.1", 0), H)
        threading.Thread(target=cls.srv.serve_forever, daemon=True).start()
        cls.base = f"http://127.0.0.1:{cls.srv.server_port}"

    @classmethod
    def tearDownClass(cls):
        cls.srv.shutdown()
        cls.srv.server_close()

    def test_statuses(self):
        with redirect_stdout(io.StringIO()):
            self.assertEqual(ce.main([self.base + "/health"]), 0)
            self.assertEqual(ce.main([self.base + "/nope", "404"]), 0)
            self.assertEqual(ce.main([self.base + "/nope"]), 1)
            self.assertEqual(ce.main(["http://127.0.0.1:1/x"]), 1)
            self.assertEqual(ce.main([]), 2)


if __name__ == "__main__":
    unittest.main()
