class Logconvert < Formula
  desc "Professional video log conversion and color grading tool"
  homepage "https://github.com/logconvert/logconvert"
  url "https://github.com/logconvert/logconvert/releases/download/v0.1.0/logconvert-x86_64-unknown-linux-gnu.tar.gz"
  sha256 "REPLACE_WITH_ACTUAL_SHA256"
  license "MIT OR Apache-2.0"

  depends_on "ffmpeg"
  depends_on "openssl"

  def install
    bin.install "logconvert"
    # Install shell completions
    bash_completion.install "completions/logconvert.bash"
    zsh_completion.install "completions/logconvert.zsh"
    fish_completion.install "completions/logconvert.fish"
  end

  test do
    system "#{bin}/logconvert", "--version"
    system "#{bin}/logconvert", "--help"
  end
end