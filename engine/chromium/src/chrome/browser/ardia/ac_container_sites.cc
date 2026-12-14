// Copyright 2026 Ardia. Apache-2.0.

#include <memory>
#include <optional>
#include <string_view>

#include "base/memory/scoped_refptr.h"
#include "chrome/browser/ardia/ac_container_partitions.h"
#include "chrome/browser/profiles/profile.h"
#include "content/public/browser/navigation_controller.h"
#include "content/public/browser/site_instance.h"
#include "content/public/browser/storage_partition_config.h"
#include "content/public/browser/web_contents.h"
#include "ui/base/page_transition_types.h"
#include "url/gurl.h"

namespace ardia {
namespace {

constexpr char kSiteForBlankPages[] = "about:ardia-container";

GURL SiteUrlFor(const GURL& url) {
  return content::SiteInstance::ShouldAssignSiteForURL(url)
             ? url
             : GURL(kSiteForBlankPages);
}

}

scoped_refptr<content::SiteInstance> ContainerSiteInstance(
    Profile* profile,
    std::string_view container,
    const GURL& url) {
  const std::optional<content::StoragePartitionConfig> config =
      ContainerPartitionConfig(profile, container);
  if (!config) {
    return nullptr;
  }
  return content::SiteInstance::CreateForFixedStoragePartition(
      profile, SiteUrlFor(url), *config);
}

std::unique_ptr<content::WebContents> NewContainerContents(
    Profile* profile,
    std::string_view container,
    const GURL& url) {
  scoped_refptr<content::SiteInstance> site_instance =
      ContainerSiteInstance(profile, container, url);
  if (!site_instance) {
    return nullptr;
  }
  std::unique_ptr<content::WebContents> contents = content::WebContents::Create(
      content::WebContents::CreateParams(profile, site_instance.get()));
  content::NavigationController::LoadURLParams load(url);
  load.transition_type = ui::PAGE_TRANSITION_TYPED;
  contents->GetController().LoadURLWithParams(load);
  return contents;
}

}
