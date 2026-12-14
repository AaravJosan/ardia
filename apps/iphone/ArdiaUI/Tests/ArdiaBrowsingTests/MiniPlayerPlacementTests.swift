import ArdiaDesign
import ArdiaShell
import CoreGraphics
import Testing
@testable import ArdiaBrowsing

@Suite struct MiniPlayerPlacementTests {
  @Test func `the deck and Start show the full card, like Expo's global mini player`() {
    #expect(MiniPlayerRules.state(surface: .deck, bar: nil) == .card)
    #expect(MiniPlayerRules.state(surface: .start, bar: nil) == .card)
    #expect(MiniPlayerRules.state(surface: .deck, bar: .folded) == .card)
    #expect(MiniPlayerRules.state(surface: .start, bar: .hidden) == .card)
  }

  @Test func `only browsing folds it beside the pill or hides it with the bar`() {
    #expect(MiniPlayerRules.state(surface: .browsing, bar: .expanded) == .card)
    #expect(MiniPlayerRules.state(surface: .browsing, bar: .folded) == .beside)
    #expect(MiniPlayerRules.state(surface: .browsing, bar: .hidden) == .hidden)
    #expect(MiniPlayerRules.state(surface: .browsing, bar: nil) == .card)
  }

  @Test func `the deck and Start follow the Incognito side, browsing follows the page`() {
    #expect(MiniPlayerRules.viewingPrivate(surface: .deck, selectedIsPrivate: false, incognito: true))
    #expect(!MiniPlayerRules.viewingPrivate(surface: .start, selectedIsPrivate: nil, incognito: false))
    #expect(MiniPlayerRules.viewingPrivate(surface: .browsing, selectedIsPrivate: true, incognito: false))
    #expect(MiniPlayerRules.viewingPrivate(surface: .browsing, selectedIsPrivate: nil, incognito: true))
  }

  @Test func `toasts make room only for the full card, like setMiniPlayerRoom`() {
    #expect(MiniPlayerRules.liftsToasts(.card))
    #expect(!MiniPlayerRules.liftsToasts(.beside))
    #expect(!MiniPlayerRules.liftsToasts(.hidden))
  }

  @Test func `it fades in and out with Expo's timing and folds with the bar`() {
    #expect(MiniPlayerMotion.change(from: .hidden, to: .card) == .enter)
    #expect(MiniPlayerMotion.change(from: .hidden, to: .beside) == .enter)
    #expect(MiniPlayerMotion.change(from: .card, to: .hidden) == .exit)
    #expect(MiniPlayerMotion.change(from: .card, to: .beside) == .fold)
    #expect(MiniPlayerMotion.change(from: .card, to: .card) == .stay)
    #expect(MiniPlayerMotion.enter.duration == 0.18)
    #expect(MiniPlayerMotion.exit.duration == 0.15)
    #expect(MiniPlayerMotion.travel == 8)
  }
}
