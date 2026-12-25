# The program needs nothing else: `tools/package.sh server` puts it here.
FROM scratch
COPY --chmod=755 drago-server /drago-server
USER 65532:65532
ENTRYPOINT ["/drago-server"]
