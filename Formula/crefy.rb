class Crefy < Formula
  desc "Find broken paths before visitors get lost"
  homepage "https://github.com/cr0hn/crefy"
  license "MIT"
  depends_on :macos

  on_arm do
    on_macos do
      url "https://github.com/cr0hn/crefy/releases/download/v0.2.1/crefy-v0.2.1-aarch64-apple-darwin.tar.gz"
      sha256 "f197adf9704587707407743ea6a2d9ee8a5b762055017ed976ecc7b0d89fdaca"
    end
  end

  on_intel do
    on_macos do
      url "https://github.com/cr0hn/crefy/releases/download/v0.2.1/crefy-v0.2.1-x86_64-apple-darwin.tar.gz"
      sha256 "ff9b2ea28d03dcecc81f1c62136faf2c0d19df13ee7751c539a20d0310ed06ef"
    end
  end

  def install
    bin.install "crefy"
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/crefy --version")
  end
end
