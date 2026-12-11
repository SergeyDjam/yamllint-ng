# syntax=docker/dockerfile:1.7
#
# Static, scratch-based image for yamllint-ng.
#
# The build context is prepared by .github/workflows/release.yml:
#
#   docker-context/
#   ├── amd64/yamllint
#   ├── arm64/yamllint
#   ├── riscv64/yamllint
#   ├── Dockerfile
#   ├── LICENSE
#   └── README.md
#
# All binaries are built for *-unknown-linux-musl and are fully static, so the
# runtime image contains only the executable and license/readme files.

FROM scratch

ARG TARGETARCH

COPY ${TARGETARCH}/yamllint /usr/local/bin/yamllint
COPY LICENSE /licenses/LICENSE
COPY NOTICE /licenses/NOTICE
COPY README.md /README.md
COPY UPSTREAM.md /UPSTREAM.md

# Run as root by default: the image only reads mounted files and does not need
# a writable root filesystem. This avoids permission surprises with bind mounts.
WORKDIR /work

ENTRYPOINT ["/usr/local/bin/yamllint"]
CMD ["--help"]
