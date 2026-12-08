class Crefy < Formula
  desc "Find broken paths before visitors get lost"
  homepage "https://github.com/cr0hn/crefy"
  license "MIT"
  depends_on :macos

  on_arm do
    on_macos do
      url "https://github.com/cr0hn/crefy/releases/download/v0.2.0/crefy-v0.2.0-aarch64-apple-darwin.tar.gz"
      sha256 "376e7d52a6b00601a88649e5788d3748f47e533fc5853d8fb51f4e9a3ab45a12"
    end
  end

  on_intel do
    on_macos do
      url "https://github.com/cr0hn/crefy/releases/download/v0.2.0/crefy-v0.2.0-x86_64-apple-darwin.tar.gz"
      sha256 "3a6a760ba3619f00fc27fc25bda5044be2056d80521e68cdc4296f7915162f7d"
    end
  end

  def install
    bin.install "crefy"
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/crefy --version")
  end
end
