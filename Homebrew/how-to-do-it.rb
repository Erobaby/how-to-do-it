class HowToDoIt < Formula
  desc "AI-powered command-line assistant - translate natural language to shell commands"
  homepage "https://github.com/wangchunsheng/how-to-do-it"
  url "https://github.com/wangchunsheng/how-to-do-it"
  license "MIT"

  depends_on "rust" => :build

  def install
    system "cargo", "install", "--locked", "--root", prefix, "."
  end

  def post_install
    # Create default config directory
    config_dir = Pathname.getwd home_library_path/"Preferences"/"how-to-do-it"
    config_dir.mkpath unless config_dir.exist?
  end

  test do
    system "#{bin}/how", "--version"
  end
end
