import unittest

from support import LINUX, ROOT, compile_and_run, inline_body

HOST = (LINUX / 'ac_linux_app_host.cc').read_text()


def between(body, start, end):
    begin = body.index(start)
    return body[begin:body.index(end, begin)]


class ProfileHoldTests(unittest.TestCase):
    def needs(self, body, needle, why):
        self.assertTrue(needle in body, f'{why}: expected {needle!r}')

    def test_a_profile_stays_loaded_while_a_window_that_shows_it_holds_it(self):
        output = compile_and_run(self, 'profile-holds', [
            ROOT / 'tests/profile_holds_test.cc', LINUX / 'ac_linux_app_core.cc',
        ])
        self.assertEqual(output, 'ok\n')

    def test_a_page_made_for_a_window_holds_the_profile_before_its_last_tab_can_close(self):
        new_page = inline_body(HOST, '  Browser* NewPage(uint64_t parent, Profile* profile) {')
        self.needs(new_page, 'HoldProfileForWindow(parent, profile);', 'NewPage does not hold the window\'s profile')
        self.assertLess(new_page.index('core_.CreateHostedBrowser(profile, this)'),
                        new_page.index('HoldProfileForWindow(parent, profile);'))
        self.assertLess(new_page.index('HoldProfileForWindow(parent, profile);'),
                        new_page.index('hosted_[browser] = hosted;'))

    def test_a_tab_moved_whole_into_a_window_and_a_tab_shown_there_hold_the_profile_too(self):
        place = inline_body(HOST, '  bool PlaceTabInParent(content::WebContents* contents,')
        reparent = between(place, 'if (owns_browser && from->GetTabStripModel()->count() == 1) {', 'return true;')
        self.needs(reparent, 'current->second.parent = parent;', 'the reparent branch moved')
        self.needs(reparent, 'HoldProfileForWindow(parent, profile);', 'a tab moved whole into a window does not hold its profile')
        self.assertLess(reparent.index('current->second.parent = parent;'),
                        reparent.index('HoldProfileForWindow(parent, profile);'))
        show = between(HOST, 'base::DictValue ShowTab(const base::DictValue& args, uint64_t parent) {',
                       'base::DictValue CloseTab(')
        self.needs(show, 'hosted.parent = parent;', 'ShowTab moved')
        self.needs(show, 'HoldProfileForWindow(parent, browser->GetProfile());', 'a tab shown in a window does not hold its profile')
        self.assertLess(show.index('hosted.parent = parent;'),
                        show.index('HoldProfileForWindow(parent, browser->GetProfile());'))

    def test_the_hold_is_a_browser_window_keep_alive_for_regular_profiles_of_a_live_window(self):
        for include in (
            '#include "ardia/linux/ac_linux_profile_holds.h"',
            '#include "chrome/browser/profiles/keep_alive/profile_keep_alive_types.h"',
            '#include "chrome/browser/profiles/keep_alive/scoped_profile_keep_alive.h"',
        ):
            self.needs(HOST, include, 'the host does not include what the hold needs')
        self.needs(HOST, 'linux_app::ProfileHolds<Profile, ScopedProfileKeepAlive> profile_holds_;',
                   'the host keeps no holds')
        hold = inline_body(HOST, '  void HoldProfileForWindow(uint64_t window, Profile* profile) {')
        for condition in (
            'library_stopped_',
            'quit_committed_',
            '!attached_windows_.Contains(window)',
            'profile->IsOffTheRecord()',
            'profile->ShutdownStarted()',
            '!g_browser_process',
            'g_browser_process->IsShuttingDown()',
            'profile_holds_.Take(window, profile,',
            'ScopedProfileKeepAlive::TryAcquire(',
            'ProfileKeepAliveOrigin::kBrowserWindow',
        ):
            self.needs(hold, condition, 'the hold is not limited to a regular profile of a live window')

    def test_a_window_closing_a_profile_being_closed_and_quitting_release_the_holds(self):
        detach = inline_body(HOST, '  void DetachWindow(uint64_t window_handle) {')
        self.needs(detach, 'profile_holds_.ReleaseWindow(window_handle);', 'DetachWindow keeps the window\'s holds')
        self.assertLess(detach.index('profile_holds_.ReleaseWindow(window_handle);'),
                        detach.index('attached_windows_.Detach(window_handle);'))
        detach_all = inline_body(HOST, '  void DetachAllWindows() {')
        self.needs(detach_all, 'profile_holds_.ReleaseAll();', 'DetachAllWindows keeps holds')
        stop = inline_body(HOST, '  void StopLibrary() {')
        self.assertLess(stop.index('DetachAllWindows();'), stop.index('keep_alive_.reset();'))
        fail = inline_body(HOST, '  void FailStart(const std::string& reason) {')
        self.needs(fail, 'DetachAllWindows();', 'a failed start keeps holds')
        close = inline_body(HOST, '  void CloseBrowsersOfProfile(Profile* profile) {')
        self.needs(close, 'profile_holds_.ReleaseProfile(profile);', 'closing a profile\'s browsers keeps its holds')
        self.assertLess(close.index('profile_holds_.ReleaseProfile(profile);'),
                        close.index('core_.CloseBrowsersOfProfile('))

    def test_the_build_compiles_the_holds_against_the_keep_alive_target(self):
        build = (LINUX / 'BUILD.gn').read_text()
        self.needs(build, '"ac_linux_profile_holds.h"', 'BUILD.gn does not list the holds header')
        self.needs(build, '"//chrome/browser/profiles/keep_alive"', 'BUILD.gn does not depend on the keep-alive target')


if __name__ == '__main__':
    unittest.main()
