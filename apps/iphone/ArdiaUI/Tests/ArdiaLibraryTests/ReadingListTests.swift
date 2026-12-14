import ArdiaShell
import Foundation
import Testing
@testable import ArdiaLibrary

struct ReadingListTests {
  static let start = Date(timeIntervalSince1970: 1_800_000_000)

  func entry(_ path: String, title: String, minutes: Double, read: Bool = false) -> ReadingListEntry {
    ReadingListEntry(
      url: "https://example.com/" + path, title: title, host: "example.com", addedAt: Self.start.addingTimeInterval(minutes * 60),
      readAt: read ? Self.start.addingTimeInterval(minutes * 60 + 30) : nil)
  }

  @Test func `adding, marking and removing round trip through the source`() async throws {
    let clock = Self.start
    let source = PreviewLibrarySource(now: { clock })
    let first = try await source.addToReadingList(url: "https://swift.org/blog", title: "Swift Blog")
    #expect(first.host == "swift.org")
    #expect(!first.isRead)
    try await source.addToReadingList(url: "https://rust-lang.org/", title: "Rust")
    #expect(try await source.readingList(unreadOnly: true, limit: 10).count == 2)
    try await source.markReadingListItem(url: "https://swift.org/blog", read: true)
    #expect(try await source.readingList(unreadOnly: true, limit: 10).map(\.url) == ["https://rust-lang.org/"])
    #expect(try await source.readingList(unreadOnly: false, limit: 10).count == 2)
    try await source.markReadingListItem(url: "https://swift.org/blog", read: false)
    #expect(try await source.readingList(unreadOnly: true, limit: 10).count == 2)
    try await source.removeFromReadingList(urls: ["https://rust-lang.org/", "https://missing.example/"])
    #expect(try await source.readingList(unreadOnly: false, limit: 10).map(\.url) == ["https://swift.org/blog"])
    #expect(try await source.readingList(unreadOnly: false, limit: 0).isEmpty)
  }

  @Test func `adding a saved page again keeps one entry and marks it unread`() async throws {
    let source = PreviewLibrarySource(readingList: [entry("a", title: "A", minutes: 0, read: true)])
    let again = try await source.addToReadingList(url: "https://example.com/a", title: "A again")
    #expect(!again.isRead)
    #expect(again.title == "A again")
    #expect(try await source.readingList(unreadOnly: false, limit: 10).count == 1)
  }

  @Test func `the unread filter hides read pages and search looks at title, link and host`() {
    let entries = [
      entry("swift", title: "Swift Concurrency", minutes: 3),
      entry("rust", title: "Rust Ownership", minutes: 2, read: true),
      entry("go", title: "", minutes: 1),
    ]
    #expect(ReadingListFilter.unread.shown(entries, query: "").map(\.title) == ["Swift Concurrency", ""])
    #expect(ReadingListFilter.all.shown(entries, query: "").map(\.title) == ["Swift Concurrency", "Rust Ownership", ""])
    #expect(ReadingListFilter.all.shown(entries, query: "ownership").map(\.title) == ["Rust Ownership"])
    #expect(ReadingListFilter.unread.shown(entries, query: "ownership").isEmpty)
    #expect(ReadingListFilter.all.shown(entries, query: "/go").count == 1)
    #expect(ReadingListFilter.all.shown(entries, query: "  example.com ").count == 3)
    #expect(entries[2].displayTitle == "example.com")
    #expect(ReadingListFilter.unread.unreadOnly && !ReadingListFilter.all.unreadOnly)
  }

  @Test func `newest saves come first and ties keep a stable order`() {
    let entries = [entry("b", title: "B", minutes: 1), entry("a", title: "A", minutes: 1), entry("c", title: "C", minutes: 2)]
    #expect(ReadingListFilter.all.shown(entries, query: "").map(\.title) == ["C", "A", "B"])
  }

  @Test func `the library has a reading list section between bookmarks and downloads`() {
    #expect(LibrarySection.allCases == [.history, .bookmarks, .readingList, .downloads])
    #expect(LibrarySection(rawValue: "readingList") == .readingList)
  }
}

struct LibraryStartShelfTests {
  @Test func `the reading list shelf shows unread pages only`() async {
    let now = Date()
    let source = PreviewLibrarySource(readingList: [
      ReadingListEntry(url: "https://a.example/", title: "A", host: "a.example", addedAt: now),
      ReadingListEntry(url: "https://b.example/", title: "B", host: "b.example", addedAt: now.addingTimeInterval(-60), readAt: now),
    ])
    let shelf = LibraryStartShelf(source: source)
    #expect(await shelf.items(for: .readingList, limit: 8).map(\.url) == ["https://a.example/"])
    await shelf.markRead(url: "https://a.example/")
    #expect(await shelf.items(for: .readingList, limit: 8).isEmpty)
    #expect(await shelf.items(for: .readingList, limit: 0).isEmpty)
  }

  @Test func `the bookmarks shelf reaches into folders when the top level has no links`() async {
    let source = PreviewLibrarySource(bookmarks: [
      BookmarkNode(id: "bar", parentId: nil, title: "Bookmarks Bar", url: nil, childCount: 2),
      BookmarkNode(id: "b1", parentId: "bar", title: "One", url: "https://one.example/", host: "one.example"),
      BookmarkNode(id: "b2", parentId: "bar", title: "Two", url: "https://two.example/", host: "two.example"),
      BookmarkNode(id: "b3", parentId: "bar", title: "One Again", url: "https://one.example/", host: "one.example"),
    ])
    let shelf = LibraryStartShelf(source: source)
    #expect(await shelf.items(for: .bookmarks, limit: 8).map(\.title) == ["One", "Two"])
    #expect(await shelf.items(for: .bookmarks, limit: 1).map(\.title) == ["One"])
  }

  @Test func `the history shelf drops repeat visits and respects the limit`() async {
    let now = Date()
    let visits = (0..<6).map { index in
      HistoryVisit(id: "v\(index)", url: "https://site\(index % 3).example/", title: "Site \(index % 3)", host: "site.example", visitedAt: now.addingTimeInterval(-Double(index) * 60), fromThisDevice: true)
    }
    let shelf = LibraryStartShelf(source: PreviewLibrarySource(visits: visits))
    let items = await shelf.items(for: .history, limit: 5)
    #expect(items.map(\.url) == ["https://site0.example/", "https://site1.example/", "https://site2.example/"])
    #expect(await shelf.items(for: .history, limit: 2).count == 2)
  }
}
