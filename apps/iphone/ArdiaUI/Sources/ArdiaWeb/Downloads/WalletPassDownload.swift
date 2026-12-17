#if os(iOS)
import Foundation
import PassKit
import UIKit
import WebKit

final class WalletPassDownload: NSObject, WKDownloadDelegate {
  private static let largestPassBytes = 16 * 1024 * 1024
  private static var active: [WKDownload: WalletPassDownload] = [:]
  private let file = FileManager.default.temporaryDirectory.appending(path: UUID().uuidString)
  private weak var downloads: DownloadCenter?
  private var name = DownloadName.fallback

  static func handles(_ navigation: WKNavigationResponse) -> Bool {
    navigation.isForMainFrame && PKAddPassesViewController.canAddPasses()
      && ResponseDownload.isWalletPass(mimeType: navigation.response.mimeType, suggestedFilename: navigation.response.suggestedFilename)
  }

  static func start(_ download: WKDownload, reportingTo downloads: DownloadCenter?) {
    let delegate = WalletPassDownload()
    delegate.downloads = downloads
    active[download] = delegate
    download.delegate = delegate
  }

  deinit {
    try? FileManager.default.removeItem(at: file)
  }

  func download(_ download: WKDownload, decideDestinationUsing response: URLResponse, suggestedFilename: String) async -> URL? {
    name = DownloadName.shown(suggested: suggestedFilename, url: response.url)
    return file
  }

  func downloadDidFinish(_ download: WKDownload) {
    defer { Self.active[download] = nil }
    guard let size = try? file.resourceValues(forKeys: [.fileSizeKey]).fileSize, size <= Self.largestPassBytes,
      let data = try? Data(contentsOf: file), let pass = try? PKPass(data: data),
      let controller = PKAddPassesViewController(pass: pass), let top = TextShare.topController()
    else {
      downloads?.onFailure?(name, .invalidPass)
      return
    }
    top.present(controller, animated: true)
  }

  func download(_ download: WKDownload, didFailWithError error: any Error, resumeData: Data?) {
    Self.active[download] = nil
    let error = error as NSError
    let reason = DownloadFailureReason.from(domain: error.domain, code: error.code)
    guard reason != .cancelled else { return }
    downloads?.onFailure?(name, reason)
  }
}
#endif
