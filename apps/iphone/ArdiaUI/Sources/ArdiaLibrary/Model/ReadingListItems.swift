import Foundation

nonisolated public struct ReadingListEntry: Identifiable, Hashable, Sendable {
  public var url: String
  public var title: String
  public var host: String
  public var addedAt: Date
  public var readAt: Date?

  public init(url: String, title: String, host: String, addedAt: Date, readAt: Date? = nil) {
    self.url = url
    self.title = title
    self.host = host
    self.addedAt = addedAt
    self.readAt = readAt
  }

  public var id: String { url }
  public var isRead: Bool { readAt != nil }
  public var displayTitle: String { title.isEmpty ? (host.isEmpty ? url : host) : title }
}

nonisolated public enum ReadingListFilter: String, Hashable, Sendable, CaseIterable, Identifiable {
  case unread
  case all

  public var id: String { rawValue }

  public var title: String {
    switch self {
    case .unread: String(localized: "Unread")
    case .all: String(localized: "All")
    }
  }

  public var unreadOnly: Bool { self == .unread }

  public func shown(_ entries: [ReadingListEntry], query: String) -> [ReadingListEntry] {
    let trimmed = query.trimmingCharacters(in: .whitespacesAndNewlines)
    return entries
      .filter { !unreadOnly || !$0.isRead }
      .filter { trimmed.isEmpty || $0.title.localizedStandardContains(trimmed) || $0.url.localizedStandardContains(trimmed) || $0.host.localizedStandardContains(trimmed) }
      .sorted { $0.addedAt == $1.addedAt ? $0.url < $1.url : $0.addedAt > $1.addedAt }
  }
}
