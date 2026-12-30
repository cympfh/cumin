# `docs/` is cleaned by the first one
build:
	mdbook build
	mdbook build ja

serve:
	mdbook serve

# Requires the latest `cuminc`
check:
	python3 check.py
