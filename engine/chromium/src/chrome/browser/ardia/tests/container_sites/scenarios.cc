#include <cstdio>
#include <cstdlib>
#include <optional>
#include <string>
#include <string_view>
#include <vector>

#include "chrome/browser/ardia/ac_container_partitions.h"
#include "chrome/browser/profiles/profile.h"
#include "content/public/browser/site_instance.h"
#include "content/public/browser/storage_partition_config.h"
#include "content/public/browser/web_contents.h"

namespace ardia {
std::optional<content::StoragePartitionConfig> ContainerPartitionConfig(Profile*, std::string_view container) {
  if (container.empty()) return std::nullopt;
  return content::StoragePartitionConfig("ardia-container-" + std::string(container));
}
}

namespace {

int failures = 0;

void Expect(bool condition, const char* scenario, const char* what) {
  if (!condition) {
    std::printf("FAIL %s: %s\n", scenario, what);
    ++failures;
  }
}

const content::StoragePartitionConfig kWork("ardia-container-work");

void ABlankContainerPageKeepsItsContainerStorage() {
  const char* scenario = "New Tab in Container opens a blank page";
  Profile profile;
  std::unique_ptr<content::WebContents> page = ardia::NewContainerContents(&profile, "work", GURL("about:blank"));
  Expect(page != nullptr, scenario, "the page is made");
  if (!page) return;
  Expect(page->GetSiteInstance()->HasSite(), scenario, "its site instance has a site, so Chromium keeps the container's storage for the next page");
  Expect(page->GetSiteInstance()->GetStoragePartitionConfig() == kWork, scenario, "its storage is the container's");
  const std::vector<content::NavigationController::LoadURLParams>& loads = page->GetController().loads;
  Expect(loads.size() == 1, scenario, "it loads once");
  if (loads.size() != 1) return;
  Expect(loads[0].url == GURL("about:blank"), scenario, "it still shows a blank page");
  Expect(loads[0].transition_type == ui::PAGE_TRANSITION_TYPED, scenario, "it loads as typed");
}

void ARestoredBlankEntryKeepsItsContainerStorage() {
  const char* scenario = "a container tab restored on a blank entry";
  Profile profile;
  scoped_refptr<content::SiteInstance> site = ardia::ContainerSiteInstance(&profile, "work", GURL("about:blank#restored"));
  Expect(site && site->HasSite(), scenario, "its site instance has a site");
  Expect(site && site->GetStoragePartitionConfig() == kWork, scenario, "its storage is the container's");
}

void AWebPageUsesItsOwnSite() {
  const char* scenario = "a container tab opened on a web page";
  Profile profile;
  std::unique_ptr<content::WebContents> page = ardia::NewContainerContents(&profile, "work", GURL("https://mail.example.test/inbox"));
  Expect(page && page->GetSiteInstance()->created_for() == GURL("https://mail.example.test/inbox"), scenario, "its site instance is made for the page itself");
  Expect(page && page->GetSiteInstance()->GetStoragePartitionConfig() == kWork, scenario, "its storage is the container's");
  Expect(page && page->GetController().loads.size() == 1 && page->GetController().loads[0].url == GURL("https://mail.example.test/inbox"), scenario, "it loads the page");
}

void NoContainerMakesNoPage() {
  const char* scenario = "an empty container id";
  Profile profile;
  Expect(ardia::NewContainerContents(&profile, "", GURL("about:blank")) == nullptr, scenario, "no page is made in the default storage");
  Expect(!ardia::ContainerSiteInstance(&profile, "", GURL("https://example.test/")), scenario, "no site instance is made");
}

}

int main() {
  ABlankContainerPageKeepsItsContainerStorage();
  ARestoredBlankEntryKeepsItsContainerStorage();
  AWebPageUsesItsOwnSite();
  NoContainerMakesNoPage();
  if (failures) return EXIT_FAILURE;
  std::printf("container site scenarios passed\n");
  return EXIT_SUCCESS;
}
