install:
	@echo "lindexer v0.1.0-beta, (C) 2026 ghlilith1k"
	@echo "see https://github.com/ghlilith1k/lindexer for details"
	@echo "running on:"
	@uname -o
	@echo "compiling and installing lindexer v0.1.0-beta"
	@echo "please wait..."
	@cargo build --release --target-dir build
	@sudo install -m 755 build/release/lindexer /usr/local/bin/lindexer
	@echo "lindexer installed at /usr/local/bin/lindexer"