import subprocess
import sys
import unittest

from xv6.tests.boot_smoke import SmokeFailure, check_shell


class ShellCheckTest(unittest.TestCase):
    def run_console(self, code, **options):
        prefix = (
            'import sys\n'
            'print("init: starting sh")\n'
            'print("$ ", end="", flush=True)\n'
            'command = sys.stdin.readline().strip()\n'
            'print(command)\n'
        )
        with subprocess.Popen(
            [sys.executable, "-u", "-c", prefix + code],
            stdin=subprocess.PIPE, stdout=subprocess.PIPE,
        ) as process:
            try:
                check_shell(process, 2, **options)
            finally:
                if process.poll() is None:
                    process.terminate()
                process.wait(timeout=2)

    def test_marker_and_returning_prompt(self):
        self.run_console('print(command.split()[1])\nprint("$ ", end="", flush=True)')

    def test_command_echo_alone_does_not_pass(self):
        with self.assertRaisesRegex(SmokeFailure, "standalone echo output"):
            self.run_console('print("$ ", end="", flush=True)')

    def test_marker_without_returning_prompt_does_not_pass(self):
        with self.assertRaisesRegex(SmokeFailure, "returning shell prompt"):
            self.run_console('print(command.split()[1])')

    def test_usertests_requires_success_marker(self):
        start = (
            'print(command.split()[1])\n'
            'print("$ ", end="", flush=True)\n'
            'assert sys.stdin.readline().strip() == "usertests"\n'
        )
        self.run_console(start + 'print("ALL TESTS PASSED")\nprint("$ ", end="")',
                         usertests=True)
        with self.assertRaisesRegex(SmokeFailure, "usertests success marker"):
            self.run_console(start + 'print("test failed")\nprint("$ ", end="")',
                             usertests=True)
