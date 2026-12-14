import pathlib
import re
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[1]
REPO = ROOT.parents[1]
LINUX = ROOT / 'src/ardia/linux'
DESKTOP = REPO / 'engine/ardiacore-desktop/src/ardia/desktop'
WIRE = REPO / 'crates/ardia-engine/src/wire_engine.rs'


def body(source, signature, indent='  '):
    start = source.index(signature)
    return source[start:source.index(f'\n{indent}}}\n', start)]


def top_body(source, signature):
    start = source.index(signature)
    return source[start:source.index('\n}\n', start)]


class DevToolsCallTests(unittest.TestCase):
    def setUp(self):
        self.host = (LINUX / 'ac_linux_app_host.cc').read_text()
        self.tab_calls = (DESKTOP / 'ac_desktop_tab_calls.cc').read_text()
        self.wire = WIRE.read_text()

    def test_the_app_asks_for_the_op_with_the_fields_the_engine_reads(self):
        request = body(self.wire, 'fn devtools_call(', indent=' ' * 8)
        self.assertIn('"op": "devToolsCall", "method": method, "params": params,', request)
        self.assertIn('"timeoutSeconds": timeout.as_secs_f64(),', request)
        decode = top_body(self.wire, 'pub(crate) fn decode_devtools_result(')
        self.assertIn('.get("result")', decode)

    def test_a_linux_tab_op_runs_the_devtools_call_and_answers_its_result(self):
        tab_op = body(self.host, 'void DispatchTabOp(')
        self.assertIn('ardia::desktop::DispatchDesktopTabOp(', tab_op)
        shared_op = top_body(self.tab_calls, 'bool DispatchDesktopTabOp(')
        self.assertRegex(shared_op, r'if \(op == "devToolsCall"\) \{\s*CallTabDevTools\(contents, args, reply\);'
                                    r'\s*return true;')
        call = top_body(self.tab_calls, 'void CallTabDevTools(')
        for check in ('StringArg(args, "method")', 'args.FindDouble("timeoutSeconds")',
                      'args.FindDict("params")', 'ardia::CallDevTools(', 'base::Seconds(*timeout)',
                      'answer.Set("result", std::move(*result));', 'ErrorDict('):
            self.assertIn(check, call)
        self.assertIn('#include "chrome/browser/ardia/ac_devtools_call_shared.h"', self.tab_calls)

    def test_a_call_without_a_method_or_a_positive_timeout_is_refused_before_devtools(self):
        call = top_body(self.tab_calls, 'void CallTabDevTools(')
        guard = re.search(r'if \(method\.empty\(\) \|\| !timeout \|\| !std::isfinite\(\*timeout\) \|\|'
                          r'\s*\*timeout <= 0\.0\) \{', call)
        self.assertIsNotNone(guard)
        self.assertLess(guard.start(), call.index('ardia::CallDevTools('))


if __name__ == '__main__':
    unittest.main()
