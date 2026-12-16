import unittest

import check_time


class CheckTime(unittest.TestCase):
    def test_fast_command_passes(self):
        self.assertEqual(check_time.main(["true", "5", "2"]), 0)

    def test_slow_command_fails(self):
        self.assertEqual(check_time.main(["sleep 0.05", "0.001", "1"]), 1)

    def test_failing_command_fails(self):
        self.assertEqual(check_time.main(["exit 3", "5", "1"]), 1)

    def test_usage(self):
        self.assertEqual(check_time.main([]), 2)

    def test_default_runs(self):
        self.assertEqual(check_time.main(["true", "5"]), 0)


if __name__ == "__main__":
    unittest.main()
