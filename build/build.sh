#!/bin/sh

if [ $(uname -o) == "GNU/Linux" ]; then
	OS=$(cat /etc/os-release | grep "PRETTY_NAME" | cut -d"'" -f2)
fi

if [ $(uname -o) == "darwin" ]; then
	OS="MacOS"
fi

if [ $(whoami) == "root" ]; then
	echo "Lindexer v0.1.1-beta, (C) 2026 ghlilith1k,
see https://github.com/ghlilith1k/lindexer for details.
running on $OS
compiling and installing Lindexer v0.1.1-beta
please wait..."
	cargo build --release --target-dir build
	mkdir -p /usr/local/bin
	install -m 755 ../build/release/lindexer /usr/local/bin/lindexer
	echo "Lindexer installed at /usr/local/bin/lindexer"
else 
	echo "you need to run make as root!"
fi
