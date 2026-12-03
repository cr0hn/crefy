class Crefy < Formula
  desc "Find broken paths before visitors get lost"
  homepage "https://github.com/cr0hn/crefy"
  version "0.1.1"
  license "MIT"
  depends_on :macos

  on_arm do
    on_macos do
      url "https://github.com/cr0hn/crefy/releases/download/v0.1.1/crefy-v0.1.1-aarch64-apple-darwin.tar.gz"
      sha256 "6982d915ce0520763ab64dbbb8296d90761fcd12b9e5dac4cfeaf5913336334a"
    end
  end

  on_intel do
    on_macos do
      url "https://github.com/cr0hn/crefy/releases/download/v0.1.1/crefy-v0.1.1-x86_64-apple-darwin.tar.gz"
      sha256 "dc01d63cb785fb6ee8ec6d6dd683d6dd3b8293b3d994185390c8e444329609b2"
    end
  end

  def install
    bin.install "crefy"
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/crefy --version")
  end
end
