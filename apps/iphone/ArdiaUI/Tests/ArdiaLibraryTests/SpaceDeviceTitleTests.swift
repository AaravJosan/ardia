import ArdiaLibrary
import Foundation
import Testing

@Suite struct SpaceDeviceTitleTests {
  private let now = Date(timeIntervalSince1970: 1_800_000_000)

  private func device(seen: TimeInterval?) -> SpaceDevice {
    SpaceDevice(id: "mac", name: "Studio Mac", kind: .laptop, links: [], lastSeen: seen.map { now.addingTimeInterval(-$0) })
  }

  @Test("A single Mac is labeled by place, never by its name")
  func singleMacHidesItsName() {
    let title = device(seen: 120).sectionTitle(alone: true, now: now)
    #expect(title.hasPrefix("On your Mac · "))
    #expect(!title.contains("Studio Mac"))
  }

  @Test("Several devices are told apart by name")
  func severalDevicesShowNames() {
    #expect(device(seen: 120).sectionTitle(alone: false, now: now).hasPrefix("Studio Mac · "))
  }

  @Test("Seen under a minute ago reads as just now")
  func recentReadsJustNow() {
    #expect(device(seen: 20).sectionTitle(alone: true, now: now) == "On your Mac · just now")
  }

  @Test("An unknown last-seen time shows only the place")
  func unknownSeenShowsPlace() {
    #expect(device(seen: nil).sectionTitle(alone: true, now: now) == "On your Mac")
  }
}
