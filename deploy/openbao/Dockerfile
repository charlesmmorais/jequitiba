# syntax=docker/dockerfile:1
# Imagem do OpenBao do Jequitibá para o perfil compose e o make dev (F04 do M0).
# D-1 / V-27: no OpenBao 2.7 o selo PKCS#11 é o plugin externo kms-pkcs11, que exige
# glibc. Base: imagem oficial UBI (glibc 2.39). SoftHSM v2 e plugin compilados das
# tags oficiais; o SHA-256 do plugin é conferido aqui (build), no entrypoint e pelo
# próprio OpenBao (sha256sum no bloco plugin).
#
# CA extra opcional (só para builds atrás de proxy que reassina TLS, como a sessão de
# nuvem): docker build --secret id=ca_extra,src=<arquivo.pem>. Ela não fica na imagem.

ARG OPENBAO_IMAGE=openbao/openbao-ubi:2.7.4
ARG GO_IMAGE=golang:1.27.4-bookworm

FROM ${OPENBAO_IMAGE} AS softhsm
USER 0
ARG SOFTHSM_TAG=2.7.0
RUN --mount=type=secret,id=ca_extra,required=false \
    if [ -s /run/secrets/ca_extra ]; then cp /run/secrets/ca_extra /etc/pki/ca-trust/source/anchors/ca_extra.crt && update-ca-trust; fi && \
    microdnf -y install gcc-c++ make openssl-devel autoconf automake libtool git-core && \
    git clone --depth 1 --branch "${SOFTHSM_TAG}" https://github.com/softhsm/SoftHSMv2 /src && \
    cd /src && sh autogen.sh && \
    ./configure --prefix=/opt/softhsm --sysconfdir=/etc --with-crypto-backend=openssl --disable-gost && \
    make -j"$(nproc)" && make install && \
    rm -f /etc/pki/ca-trust/source/anchors/ca_extra.crt

FROM ${GO_IMAGE} AS plugin
ARG PLUGIN_TAG=kms-pkcs11-v0.4.0
COPY deploy/openbao/plugins.sha256 /plugins.sha256
RUN --mount=type=secret,id=ca_extra,required=false \
    if [ -s /run/secrets/ca_extra ]; then export SSL_CERT_FILE=/run/secrets/ca_extra GIT_SSL_CAINFO=/run/secrets/ca_extra; fi && \
    git clone --depth 1 --branch "${PLUGIN_TAG}" https://github.com/openbao/openbao-plugins /src && \
    cd /src && \
    CGO_ENABLED=1 go build -trimpath -buildvcs=false -ldflags="-s -w -buildid=" \
      -o /out/openbao-plugin-kms-pkcs11 ./kms/pkcs11/cmd && \
    cd /out && sha256sum -c /plugins.sha256

FROM ${OPENBAO_IMAGE}
USER 0
COPY --from=softhsm /opt/softhsm /opt/softhsm
COPY deploy/openbao/softhsm2.conf /etc/softhsm2.conf
COPY --from=plugin /out/openbao-plugin-kms-pkcs11 /openbao/plugins/openbao-plugin-kms-pkcs11
COPY deploy/openbao/plugins.sha256 /openbao/plugins.sha256
COPY deploy/openbao/entrypoint.sh /usr/local/bin/jequitiba-openbao-entrypoint
RUN chmod 0755 /usr/local/bin/jequitiba-openbao-entrypoint /openbao/plugins/openbao-plugin-kms-pkcs11 && \
    ln -s /opt/softhsm/bin/softhsm2-util /usr/local/bin/softhsm2-util && \
    mkdir -p /var/lib/softhsm/tokens && chown -R openbao:openbao /var/lib/softhsm && chown -R root:root /openbao/plugins && chmod 0755 /openbao/plugins && \
    cd /openbao/plugins && sha256sum -c /openbao/plugins.sha256
ENV SOFTHSM2_CONF=/etc/softhsm2.conf
USER openbao
ENTRYPOINT ["/usr/local/bin/jequitiba-openbao-entrypoint"]
