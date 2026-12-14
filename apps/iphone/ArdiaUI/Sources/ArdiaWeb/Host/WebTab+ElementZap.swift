#if canImport(UIKit) && canImport(WebKit)
import ArdiaDesign
import ArdiaShell
import Foundation
import UIKit
import WebKit

extension WebTab {
  var zapHost: String? {
    guard state.failure == nil, let url = webView?.url, NavigationPolicy.isWebPage(url) else { return nil }
    return url.host(percentEncoded: false)?.lowercased()
  }

  public var isZapping: Bool { state.isZapping }
  public var canWidenZap: Bool { state.zap?.canWiden ?? false }
  public var canNarrowZap: Bool { state.zap?.canNarrow ?? false }
  public var canHideZap: Bool { state.zap?.canHide ?? false }
  public var canUndoZap: Bool { state.zap?.canUndo ?? false }
  public var hiddenCount: Int { state.hiddenCount }

  public func startElementZap() {
    guard state.zap == nil, state.canHideItems, zapHost != nil else { return }
    if state.isFindPresented { dismissFind() }
    state.zap = ElementZapSession()
    runZap(.start)
  }

  public func widenElementZap() {
    guard let selector = state.zap?.widen() else { return }
    runZap(.highlight, selector: selector)
    _ = session?.haptics?.play(.selection)
  }

  public func narrowElementZap() {
    guard let selector = state.zap?.narrow() else { return }
    runZap(.highlight, selector: selector)
    _ = session?.haptics?.play(.selection)
  }

  public func hideElementZap() {
    guard let host = zapHost, let selector = state.zap?.hide() else { return }
    if !state.hiddenSelectors.contains(selector) { state.hiddenSelectors.append(selector) }
    state.hiddenSelectorsHost = host
    runZap(.hide, selector: selector)
    _ = session?.haptics?.play(.commit)
    guard !isPrivate, let session else { return }
    let store = session.hiddenElements
    Task { [weak self] in
      guard !(await store.hide(selector, on: host)) else { return }
      self?.session?.model?.toasts.show(
        Toast(key: "hide-item-failed", title: String(localized: "Ardia couldn’t remember this hidden item."), tone: .warning, outcome: .error))
    }
  }

  public func undoElementZap() {
    guard let host = zapHost, let selector = state.zap?.undo() else { return }
    state.hiddenSelectors.removeAll { $0 == selector }
    runZap(.restore, selector: selector)
    runZap(.highlight, selector: "")
    _ = session?.haptics?.play(.selection)
    guard !isPrivate, let store = session?.hiddenElements else { return }
    Task { _ = await store.unhide(selector, on: host) }
  }

  public func finishElementZap() {
    guard state.zap != nil else { return }
    state.zap = nil
    runZap(.stop)
  }

  public func showHiddenItems() {
    guard let host = zapHost else { return }
    let hadAny = !state.hiddenSelectors.isEmpty
    state.hiddenSelectors = []
    state.hiddenSelectorsHost = host
    state.zap?.forgetUndo()
    runZap(.apply)
    if hadAny { _ = session?.haptics?.play(.success) }
    guard !isPrivate, let store = session?.hiddenElements else { return }
    Task { _ = await store.unhideAll(on: host) }
  }

  func elementZapPageChanged() {
    zapTask?.cancel()
    zapTask = nil
    if state.zap != nil { state.zap = nil }
    guard let host = zapHost else {
      if !state.hiddenSelectors.isEmpty { state.hiddenSelectors = [] }
      state.hiddenSelectorsHost = nil
      return
    }
    if state.hiddenSelectorsHost == host, !state.hiddenSelectors.isEmpty {
      runZap(.apply, selectors: state.hiddenSelectors)
    } else if state.hiddenSelectorsHost != host {
      state.hiddenSelectors = []
      state.hiddenSelectorsHost = host
    }
    guard let store = session?.hiddenElements else { return }
    let generation = loginArmed.document
    zapTask = Task { [weak self] in
      let saved = ElementZapSelector.sanitized(all: await store.selectors(for: host))
      guard let self, !Task.isCancelled, self.loginArmed.document == generation, self.zapHost == host else { return }
      self.zapTask = nil
      let merged = self.isPrivate ? ElementZapSelector.sanitized(all: saved + self.state.hiddenSelectors) : saved
      guard merged != self.state.hiddenSelectors else { return }
      self.state.hiddenSelectors = merged
      self.runZap(.apply, selectors: merged)
    }
  }

  func reapplyHiddenElements() {
    guard !state.hiddenSelectors.isEmpty, state.hiddenSelectorsHost == zapHost else { return }
    runZap(.apply, selectors: state.hiddenSelectors)
  }

  func receiveZap(_ message: WKScriptMessage) {
    guard message.webView === webView, message.frameInfo.isMainFrame, message.world.name == ElementZapScript.worldName, state.zap != nil else { return }
    let ladder = ElementZapLadder(message: message.body)
    let selector = state.zap?.pick(ladder)
    runZap(.highlight, selector: selector ?? "")
    _ = session?.haptics?.play(selector == nil ? .warning : .selection)
  }

  private func runZap(_ command: ElementZapScript.Command, selectors: [String] = [], selector: String = "") {
    guard let webView else { return }
    webView.callAsyncJavaScript(
      ElementZapScript.source, arguments: ElementZapScript.arguments(command, selectors: selectors, selector: selector), in: nil,
      in: .world(name: ElementZapScript.worldName)
    ) { _ in }
  }
}
#endif
