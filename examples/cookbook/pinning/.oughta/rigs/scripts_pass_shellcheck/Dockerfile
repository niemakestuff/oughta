# shellcheck 0.10.0, pinned by digest. This file is in the rig folder, so changing the pin
# changes the rig's hash and the ought shows as MODIFIED until re-locked.
FROM koalaman/shellcheck-alpine:v0.10.0@sha256:5921d946dac740cbeec2fb1c898747b6105e585130cc7f0602eec9a10f7ddb63
COPY scripts/ /scripts/
RUN shellcheck /scripts/*.sh
