#if os(iOS)
import ArdiaDesign
import ArdiaShell
import SwiftUI

struct SiteSettingsRootPage: View {
  let services: any SettingsServices
  @Environment(\.settingsActions) private var actions
  @Environment(\.pageMenuSource) private var pageMenu
  @State private var revoking: SitePermissionRow?

  var body: some View {
    Form {
      if let pageMenu, let facts = pageMenu.facts, let target = facts.currentSite {
        CurrentSiteSection(source: pageMenu, target: target, facts: facts)
          .id(target)
      }
      Section(String(localized: "Content Blocking")) {
        Toggle(isOn: services.binding(.blockingAds)) {
          TileLabel(title: String(localized: "Block Ads"), systemImage: "hand.raised.fill", tint: SettingsTint.red)
        }
        Toggle(isOn: services.binding(.blockingTrackers)) {
          TileLabel(title: String(localized: "Block Trackers"), systemImage: "eye.slash.fill", tint: SettingsTint.purple)
        }
        Toggle(isOn: services.binding(.blockingCookieBanners)) {
          TileLabel(title: String(localized: "Block Cookie Banners"), systemImage: "rectangle.slash.fill", tint: SettingsTint.orange)
        }
        SettingsPageLink(page: .filterLists, value: services.filterLists.filter(\.isOn).count.formatted())
        SettingsPageLink(page: .trustedSites, value: SettingsCopy.trustedValue(services.trustedHosts))
      }
      Section(String(localized: "Browsing")) {
        Picker(selection: services.choiceBinding(.nightShade, as: NightShadeMode.self)) {
          ForEach(NightShadeMode.allCases) { Text($0.title).tag($0) }
        } label: {
          TileLabel(title: String(localized: "Night Shade"), systemImage: "moon.fill", tint: SettingsTint.indigo)
        }
        .pickerStyle(.menu)
        .tint(SemanticColor.supporting.color)
        Picker(selection: services.choiceBinding(.swipeNavigation, as: SwipeNavigation.self)) {
          ForEach(SwipeNavigation.allCases) { Text($0.title).tag($0) }
        } label: {
          TileLabel(title: String(localized: "Swipe to Navigate"), systemImage: "hand.draw.fill", tint: SettingsTint.blue)
        }
        .pickerStyle(.menu)
        .tint(SemanticColor.supporting.color)
        Toggle(isOn: services.binding(.collapseBottomBar)) {
          TileLabel(title: String(localized: "Collapse Bottom Bar"), systemImage: "chevron.down.square.fill", tint: SettingsTint.blue)
        }
      }
      if !services.sitePermissions.isEmpty {
        Section(String(localized: "Permissions")) {
          ForEach(services.sitePermissions) { row in
            Button { revoking = row } label: {
              TileLabel(title: row.host, systemImage: "globe", tint: SettingsTint.teal, detail: SettingsCopy.permissionSummary(row.kinds))
                .frame(maxWidth: .infinity, alignment: .leading)
            }
            .buttonStyle(.ardiaRow)
            .foregroundStyle(SemanticColor.text.scheme.style)
            .swipeActions {
              Button(String(localized: "Revoke"), role: .destructive) { actions.run(.revoke(host: row.host, kind: nil)) }
            }
          }
        }
      }
    }
    .settingsChrome(SettingsPage.siteSettings.title)
    .confirmationDialog(revoking?.host ?? "", isPresented: Binding(get: { revoking != nil }, set: { if !$0 { revoking = nil } }), titleVisibility: .visible, presenting: revoking) { row in
      ForEach(row.kinds, id: \.self) { kind in
        Button(String(localized: "Revoke \(SettingsCopy.permissionSummary([kind]))"), role: .destructive) { actions.run(.revoke(host: row.host, kind: kind)) }
      }
      if row.kinds.count > 1 {
        Button(String(localized: "Revoke All"), role: .destructive) { actions.run(.revoke(host: row.host, kind: nil)) }
      }
    } message: { row in
      Text("Allowed: \(SettingsCopy.permissionSummary(row.kinds))")
    }
  }
}

public struct CurrentSiteSettings: View {
  let source: any PageMenuSource
  let site: PageMenuSite
  @Environment(\.dismiss) private var dismiss

  public init(source: any PageMenuSource, site: PageMenuSite) {
    self.source = source
    self.site = site
  }

  public var body: some View {
    NavigationStack {
      Form {
        if let facts = source.facts, facts.currentSite == site {
          CurrentSiteSection(source: source, target: site, facts: facts)
          if !site.isPrivate, !facts.site.permissions.isEmpty {
            Section(String(localized: "Permissions")) {
              ForEach(facts.site.permissions, id: \.self) { kind in
                SettingsActionRow(title: String(localized: "Revoke \(SettingsCopy.permissionSummary([kind.rawValue]))"), role: .destructive) {
                  source.perform(.revoke(kind), for: site)
                }
              }
            }
          }
        } else {
          ContentUnavailableView(String(localized: "Page Changed"), systemImage: "globe")
        }
      }
      .settingsChrome(SettingsPage.siteSettings.title)
      .toolbar {
        ToolbarItem(placement: .topBarTrailing) {
          Button(role: .close) { dismiss() }
        }
      }
    }
    .presentationDetents([.medium, .large])
  }
}

private struct CurrentSiteSection: View {
  let source: any PageMenuSource
  let target: PageMenuSite
  let facts: PageMenuFacts
  @Environment(\.settingsServices) private var services
  @State private var heldBlockers: Bool?

  private func perform(_ action: PageMenuAction) {
    source.perform(action, for: target)
  }

  var body: some View {
    let site = facts.site
    let steps = site.zoomSteps.sorted()
    let zoomOutTarget = steps.last { $0 < site.zoomPercent } ?? steps.first ?? site.zoomPercent
    let zoomInTarget = steps.first { $0 > site.zoomPercent } ?? steps.last ?? site.zoomPercent
    let canZoomOut = zoomOutTarget < site.zoomPercent
    let canZoomIn = zoomInTarget > site.zoomPercent
    Section(site.host) {
      if !target.isPrivate, site.offersBlockers {
        let blockersOn = heldBlockers ?? facts.blockersOn
        Toggle(isOn: Binding(get: { blockersOn }, set: { on in
          perform(.setBlockers(on))
          heldBlockers = source.facts?.blockersOn
        })) {
          TileLabel(
            title: String(localized: "Content Blockers"),
            systemImage: blockersOn ? "hand.raised.fill" : "hand.raised.slash.fill", tint: SettingsTint.red,
            detail: blockersOn && facts.blockedCount > 0 ? String(localized: "\(facts.blockedCount.formatted()) blocked") : nil
          )
        }
        .tint(ColorRoles.settingsSwitchTint)
        .onChange(of: facts.blockersOn) { _, _ in heldBlockers = nil }
        .onChange(of: services?.trustedHosts) { _, _ in heldBlockers = nil }
      }

      if site.offersNightShade {
        Toggle(isOn: Binding(get: { site.nightShade }, set: { perform(.setNightShade($0)) })) {
          TileLabel(title: String(localized: "Night Shade"), systemImage: "moon.fill", tint: SettingsTint.indigo)
        }
        .tint(ColorRoles.settingsSwitchTint)
      }

      LabeledContent {
        HStack(spacing: 0) {
          Button { perform(.setZoom(percent: zoomOutTarget)) } label: {
            Image(systemName: "minus")
              .textRole(.supporting)
              .fontWeight(.semibold)
              .foregroundStyle((canZoomOut ? SemanticColor.text : .icon).scheme.style)
              .frame(width: HitTarget.minimum, height: HitTarget.minimum)
              .contentShape(.rect)
          }
          .buttonStyle(.ardiaGlyphOnGlass)
          .disabled(!canZoomOut)
          .accessibilityLabel(Text("Zoom Out"))

          Button { perform(.setZoom(percent: 100)) } label: {
            Text(site.zoomPercent.formatted(.percent.scale(1)))
              .textRole(.supporting)
              .fontWeight(.medium)
              .monospacedDigit()
              .foregroundStyle(SemanticColor.text.scheme.style)
              .frame(minWidth: HitTarget.control, minHeight: HitTarget.minimum)
              .contentShape(.rect)
          }
          .buttonStyle(.ardiaGlyphOnGlass)
          .accessibilityLabel(Text("Reset Zoom"))
          .accessibilityValue(Text(site.zoomPercent.formatted(.percent.scale(1))))

          Button { perform(.setZoom(percent: zoomInTarget)) } label: {
            Image(systemName: "plus")
              .textRole(.supporting)
              .fontWeight(.semibold)
              .foregroundStyle((canZoomIn ? SemanticColor.text : .icon).scheme.style)
              .frame(width: HitTarget.minimum, height: HitTarget.minimum)
              .contentShape(.rect)
          }
          .buttonStyle(.ardiaGlyphOnGlass)
          .disabled(!canZoomIn)
          .accessibilityLabel(Text("Zoom In"))
        }
        .background(SemanticColor.rest.color, in: .capsule)
      } label: {
        TileLabel(title: String(localized: "Page Zoom"), systemImage: "textformat.size", tint: SettingsTint.blue)
      }

      Toggle(isOn: Binding(get: { site.desktopSite }, set: { perform(.setDesktopSite($0)) })) {
        TileLabel(title: String(localized: "Desktop Site"), systemImage: "desktopcomputer", tint: SettingsTint.neutral)
      }
      .tint(ColorRoles.settingsSwitchTint)
    }
  }
}

struct FilterListsPage: View {
  let services: any SettingsServices
  @Environment(\.settingsActions) private var actions
  @State private var adding = false
  @State private var restoring = false

  private var groups: [String] {
    var seen: [String] = []
    for list in services.filterLists where !seen.contains(list.group) { seen.append(list.group) }
    return seen
  }

  var body: some View {
    Form {
      SettingsHeroView(title: SettingsPage.filterLists.title, subtitle: StatusLine(SettingsCopy.filterSummary(services.filterLists)), systemImage: "shield.lefthalf.filled", tint: SettingsTint.teal) { EmptyView() }
      Section {
        SettingsActionRow(title: String(localized: "Update Now"), systemImage: "arrow.clockwise", busyTitle: String(localized: "Updating Lists…"), isBusy: services.isBusy.contains(.updatingLists)) { actions.run(.updateLists) }
      } footer: {
        Text("Tap Update Now to refresh custom lists.")
          .textRole(.tiny)
      }
      ForEach(groups, id: \.self) { group in
        Section(group) {
          ForEach(services.filterLists.filter { $0.group == group }) { list in
            NavigationLink(value: SettingsPage.filterList(list.id)) {
              Toggle(isOn: Binding(get: { list.isOn }, set: { actions.run(.setList(id: list.id, on: $0)) })) {
                TileLabel(title: list.title, systemImage: "shield.lefthalf.filled", tint: SettingsTint.teal, detail: facts(list))
              }
            }
          }
        }
      }
      Section {
        SettingsActionRow(title: String(localized: "Add a List…"), systemImage: "plus") { adding = true }
        SettingsPageLink(page: .myFilters, value: SettingsCopy.myFiltersValue(services.myFilters))
        SettingsActionRow(title: String(localized: "Restore Defaults…"), systemImage: "arrow.counterclockwise", role: .destructive) { restoring = true }
      }
    }
    .settingsChrome(SettingsPage.filterLists.title, hero: true)
    .refreshable { _ = await actions.runAndWait(.updateLists) }
    .confirmationDialog(String(localized: "Restore Default Filter Lists?"), isPresented: $restoring, titleVisibility: .visible) {
      Button(String(localized: "Restore Defaults"), role: .destructive) { actions.run(.restoreDefaultLists) }
    } message: {
      Text(SettingsCopy.restoreListsMessage(customCount: services.filterLists.filter(\.isCustom).count))
    }
    .sheet(isPresented: $adding) { AddListSheet(services: services) }
  }

  private func facts(_ list: FilterListRow) -> String {
    switch list.status {
    case .updating: String(localized: "Updating…")
    case .failed(let reason): reason
    case .ready: list.rules == 1 ? String(localized: "1 rule") : String(localized: "\(list.rules.formatted()) rules")
    }
  }
}

struct AddListSheet: View {
  let services: any SettingsServices
  @Environment(\.dismiss) private var dismiss
  @Environment(\.settingsActions) private var actions
  @Environment(\.haptics) private var haptics
  @State private var address = ""
  @State private var failure: String?
  @State private var isAdding = false
  @FocusState private var focused: Bool

  private var problem: String? { SettingsCopy.addListProblem(address) }
  private var canAdd: Bool { !address.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty && problem == nil && !isAdding }

  var body: some View {
    NavigationStack {
      Form {
        Section {
          TextField(String(localized: "List Address"), text: $address, prompt: Text(verbatim: "https://example.com/filters.txt"))
            .keyboardType(.URL)
            .textInputAutocapitalization(.never)
            .autocorrectionDisabled()
            .submitLabel(.done)
            .focused($focused)
            .disabled(isAdding)
            .onSubmit(add)
            .onChange(of: address) { failure = nil }
        } footer: {
          footer
            .textRole(.tiny)
        }
      }
      .navigationTitle(String(localized: "Add a List"))
      .navigationBarTitleDisplayMode(.inline)
      .toolbar {
        ToolbarItem(placement: .cancellationAction) {
          Button(String(localized: "Cancel")) { dismiss() }
            .disabled(isAdding)
        }
        ToolbarItem(placement: .confirmationAction) {
          if isAdding {
            ProgressView()
              .accessibilityLabel(String(localized: "Adding List"))
          } else {
            Button(String(localized: "Add"), action: add)
              .disabled(!canAdd)
          }
        }
      }
    }
    .presentationDetents([.medium, .large])
    .interactiveDismissDisabled(isAdding)
    .onAppear { focused = true }
  }

  @ViewBuilder
  private var footer: some View {
    if let failure {
      Text(failure).foregroundStyle(SemanticColor.destructive.scheme.style)
    } else if let problem {
      Text(problem)
    } else {
      Text("Adblock Plus or uBlock Origin format.")
    }
  }

  private func add() {
    guard canAdd else { return }
    isAdding = true
    let trimmed = address.trimmingCharacters(in: .whitespacesAndNewlines)
    Task {
      let added = await actions.runAndWait(.addList(url: trimmed))
      isAdding = false
      if added {
        _ = haptics?.play(.success)
        dismiss()
      } else {
        _ = haptics?.play(.error)
        failure = services.listRefusal ?? FilterListRefusal.couldNotSave.message
      }
    }
  }
}

struct FilterListPage: View {
  let services: any SettingsServices
  let id: String
  @Environment(\.settingsActions) private var actions
  @State private var removing = false

  var body: some View {
    Group {
      if let list = services.filterLists.first(where: { $0.id == id }) {
        Form {
          Section {
            Toggle(isOn: Binding(get: { list.isOn }, set: { actions.run(.setList(id: list.id, on: $0)) })) {
              TileLabel(title: String(localized: "Use This List"), systemImage: "shield.lefthalf.filled", tint: SettingsTint.teal)
            }
          } footer: {
            if list.isDefault { Text("On by default in uBlock Origin.").textRole(.tiny) }
          }
          if case .failed(let reason) = list.status {
            Section {
              TileLabel(title: reason, systemImage: "exclamationmark.triangle.fill", tint: SettingsTint.orange)
              SettingsActionRow(title: String(localized: "Try Again"), systemImage: "arrow.clockwise") { actions.run(.updateLists) }
            }
          }
          Section {
            LabeledContent(String(localized: "Last Updated"), value: list.lastUpdated ?? String(localized: "Never"))
            LabeledContent(String(localized: "Rules"), value: list.rules.formatted())
            if list.skipped > 0 { LabeledContent(String(localized: "Skipped"), value: list.skipped.formatted()) }
          } footer: {
            if list.skipped > 0 { Text("Some rules need features Safari can’t run.").textRole(.tiny) }
          }
          Section(String(localized: "Source")) {
            Text(list.source).textRole(.tiny).foregroundStyle(SemanticColor.supporting.scheme.style).textSelection(.enabled)
          }
          if list.isCustom {
            Section {
              SettingsActionRow(title: String(localized: "Remove List…"), systemImage: "trash.fill", role: .destructive) { removing = true }
            }
          }
        }
        .settingsChrome(list.title)
        .confirmationDialog(String(localized: "Remove This List?"), isPresented: $removing, titleVisibility: .visible) {
          Button(String(localized: "Remove List"), role: .destructive) { actions.run(.removeList(id: list.id)) }
        }
      } else {
        ContentUnavailableView(String(localized: "List Removed"), systemImage: "list.bullet")
      }
    }
  }
}

struct TrustedSitesPage: View {
  let services: any SettingsServices
  @Environment(\.settingsActions) private var actions

  var body: some View {
    Group {
      if services.trustedHosts.isEmpty {
        ContentUnavailableView(String(localized: "No Trusted Sites"), systemImage: "checkmark.shield", description: Text("Turn off content blockers in a site’s page menu.").font(TextRole.tiny.font))
      } else {
        Form {
          Section {
            ForEach(services.trustedHosts, id: \.self) { Text($0) }
              .onDelete { offsets in
                for index in offsets { actions.run(.untrust(host: services.trustedHosts[index])) }
              }
          }
        }
        .toolbar { EditButton() }
      }
    }
    .settingsChrome(SettingsPage.trustedSites.title)
  }
}

struct MyFiltersPage: View {
  let services: any SettingsServices
  @Environment(\.settingsActions) private var actions
  @State private var draft: String?

  var body: some View {
    let changed = draft != nil && draft != services.myFilters
    Form {
      Section {
        TextEditor(text: Binding(get: { draft ?? services.myFilters }, set: { draft = $0 }))
          .font(.system(.body, design: .monospaced))
          .frame(minHeight: 240)
          .textInputAutocapitalization(.never)
          .autocorrectionDisabled()
          .overlay(alignment: .topLeading) {
            if (draft ?? services.myFilters).isEmpty {
              Text(verbatim: "||ads.example.com^\nexample.com##.newsletter-popup")
                .font(.system(.body, design: .monospaced))
                .foregroundStyle(.tertiary)
                .padding(.top, Spacing.tight)
                .padding(.leading, 5)
                .allowsHitTesting(false)
            }
          }
      }
      Section {
        Link(destination: URL(string: "https://github.com/gorhill/uBlock/wiki/Static-filter-syntax")!) {
          TileLabel(title: String(localized: "Filter Syntax"), systemImage: "doc.text.fill", tint: SettingsTint.blue)
        }
      }
    }
    .settingsChrome(SettingsPage.myFilters.title)
    .navigationBarBackButtonHidden(changed)
    .toolbar {
      if changed {
        ToolbarItem(placement: .cancellationAction) { Button(String(localized: "Revert")) { draft = nil } }
        ToolbarItem(placement: .confirmationAction) {
          Button(String(localized: "Apply")) {
            actions.run(.setMyFilters(draft ?? ""))
            draft = nil
          }
          .buttonStyle(.glassProminent)
        }
      }
    }
  }
}

struct ClearDataPage: View {
  @Environment(\.accessibilityReduceMotion) private var reduceMotion
  let services: any SettingsServices
  @Binding var path: [SettingsPage]
  @Environment(\.settingsActions) private var actions
  @Environment(\.haptics) private var haptics
  @State private var range = ClearRange.today
  @State private var choice = ClearChoice()
  @State private var confirming = false

  var body: some View {
    let effective = choice.effective(for: range)
    Form {
      Section {
        Picker(selection: $range) {
          ForEach(ClearRange.allCases) { Text($0.title).tag($0) }
        } label: {
          TileLabel(title: String(localized: "Time Range"), systemImage: "calendar", tint: SettingsTint.red)
        }
        .pickerStyle(.menu)
        .tint(SemanticColor.supporting.color)
      }
      Section {
        Toggle(isOn: $choice.history) {
          TileLabel(title: String(localized: "History"), systemImage: "clock.fill", tint: SettingsTint.orange)
        }
        Toggle(isOn: $choice.cache) {
          TileLabel(title: String(localized: "Cache"), systemImage: "internaldrive.fill", tint: SettingsTint.neutral)
        }
        Toggle(isOn: $choice.cookies) {
          TileLabel(title: String(localized: "Cookies and Site Data"), systemImage: "globe", tint: SettingsTint.teal)
        }
        if range == .allTime {
          Toggle(isOn: $choice.archive) {
            TileLabel(title: String(localized: "Archived Tabs"), systemImage: "archivebox.fill", tint: SettingsTint.orange)
          }
        }
      } header: {
        Text("Clear")
      } footer: {
        Text(ClearDataCopy.footer(choice, range: range, syncs: services.sync.isEnabled))
          .textRole(.tiny)
          .contentTransition(.opacity)
          .animation(Motion.fade, value: choice)
      }
      Section {
        SettingsActionRow(title: String(localized: "Clear Data…"), systemImage: "trash.fill", isBusy: services.isBusy.contains(.clearing), role: .destructive) { confirming = true }
          .disabled(effective.isEmpty)
      }
    }
    .animation(reduceMotion ? nil : Motion.layout.animation, value: range)
    .settingsChrome(SettingsPage.clearData.title)
    .confirmationDialog(ClearDataCopy.title(choice, range: range), isPresented: $confirming, titleVisibility: .visible) {
      Button(String(localized: "Clear Data"), role: .destructive) {
        Task {
          if await actions.runAndWait(.clearData(effective, range)) {
            _ = haptics?.play(.success)
            if !path.isEmpty { path.removeLast() }
          }
        }
      }
    } message: {
      Text(ClearDataCopy.message(effective))
    }
  }
}
#endif
