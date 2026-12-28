#!/bin/zsh

wsm="./filepath2mime.wasm"

run_wasi() {
	cat /dev/stdin |
		wasmtime \
			run \
			"${wsm}"
}

input() {
	echo ./example.asm
	echo ./example.bz2
	echo ./example.csh
	echo ./example.docx
	echo ./example.eps
	echo path/to/file.txt
	echo path/to/archive.tar.gz
	echo path/to/archive.tar
	echo path/to/archive.xz
	echo path/to/archive.zst
	echo path/to/doc/README
}

input | run_wasi
