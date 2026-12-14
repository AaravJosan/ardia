#pragma once
#include <string>
#include <string_view>
class GURL {
 public:
  GURL() = default;
  explicit GURL(std::string_view spec) : spec_(spec) {}
  const std::string& spec() const { return spec_; }
  std::string_view scheme() const {
    const size_t colon = spec_.find(':');
    return colon == std::string::npos ? std::string_view() : std::string_view(spec_).substr(0, colon);
  }
  bool IsAboutBlank() const {
    if (scheme() != "about") return false;
    std::string_view path = std::string_view(spec_).substr(6);
    path = path.substr(0, path.find_first_of("?#"));
    return path == "blank" || path == "blank/";
  }
  bool operator==(const GURL&) const = default;

 private:
  std::string spec_;
};
