# Imagen para compilar Silb en Linux con el backend Vulkan de whisper.cpp.
#
# Para qué: el AppImage publicado en la 0.9.1 salió de CPU (`cargo build
# --release` a secas). Esta imagen añade lo que pide el backend Vulkan de ggml
# y deja compilar el AppImage en Docker, sin compilar en el equipo de pruebas.
#
#   docker build -f packaging/docker/linux-vulkan.Dockerfile \
#                -t silb-linux-vulkan:22.04 packaging/docker
#
# Lo usa scripts/build-linux-docker-vulkan.sh; no hace falta a mano.
#
# Base Ubuntu 22.04: el binario pide glibc 2.35 como máximo y arranca en
# Debian 12 / Ubuntu 22.04 en adelante.
FROM ubuntu:22.04

ENV DEBIAN_FRONTEND=noninteractive

RUN apt-get update -qq \
 && apt-get install -y -qq --no-install-recommends \
      ca-certificates curl xz-utils file build-essential cmake clang libclang-dev \
      pkg-config libxkbcommon-dev libwayland-dev libfontconfig1-dev libasound2-dev \
      libdbus-1-dev libglib2.0-dev libgtk-3-dev libayatana-appindicator3-dev \
      libxdo-dev libvulkan-dev libglm-dev \
 && rm -rf /var/lib/apt/lists/*

# glslc y cabeceras Vulkan 1.4 sacadas del SDK oficial de LunarG:
# - glslc: Ubuntu 22.04 no trae paquete y ggml lo exige para compilar los
#   shaders del backend Vulkan (find_package(Vulkan COMPONENTS glslc)).
# - cabeceras: las de Ubuntu son la 1.3.204 y ggml usa cosas de la 1.4
#   (VK_KHR_cooperative_matrix, VkLayerSettingEXT, vk::DriverId::eMesaDozen).
#   Sin esto la compilación falla en ggml-vulkan.cpp.
RUN curl -fsSL -o /tmp/vk.tar.xz \
      https://sdk.lunarg.com/sdk/download/1.4.363.0/linux/vulkansdk-linux-x86_64-1.4.363.0.tar.xz \
 && mkdir -p /opt/vksdk \
 && tar -xJf /tmp/vk.tar.xz -C /opt/vksdk --wildcards \
      '*/x86_64/bin/glslc' \
      '*/x86_64/include/vulkan/*' \
      '*/x86_64/include/vk_video/*' \
 && rm /tmp/vk.tar.xz \
 && ln -sf /opt/vksdk/1.4.363.0/x86_64/bin/glslc /usr/local/bin/glslc \
 && cp -a /opt/vksdk/1.4.363.0/x86_64/include/vulkan/. /usr/include/vulkan/ \
 && cp -a /opt/vksdk/1.4.363.0/x86_64/include/vk_video/. /usr/include/vk_video/ \
 && glslc --version \
 && grep -m1 VK_HEADER_VERSION_COMPLETE /usr/include/vulkan/vulkan_core.h

# CMake de Ubuntu 22.04 (3.22) no conoce el componente "glslc" de Vulkan; el
# binario oficial de Kitware sí.
RUN curl -fsSL -o /tmp/cmake.tar.gz \
      https://github.com/Kitware/CMake/releases/download/v3.31.6/cmake-3.31.6-linux-x86_64.tar.gz \
 && tar -xzf /tmp/cmake.tar.gz -C /opt \
 && rm /tmp/cmake.tar.gz \
 && ln -sf /opt/cmake-3.31.6-linux-x86_64/bin/cmake /usr/local/bin/cmake \
 && ln -sf /opt/cmake-3.31.6-linux-x86_64/bin/ctest /usr/local/bin/ctest \
 && cmake --version

# Toolchain fijo del proyecto (rust-toolchain.toml: 1.91).
ENV RUSTUP_HOME=/usr/local/rustup \
    CARGO_HOME=/usr/local/cargo \
    PATH=/usr/local/cargo/bin:$PATH
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \
      | sh -s -- -y --profile minimal --default-toolchain 1.91 >/dev/null \
 && chmod -R a+w "$RUSTUP_HOME" "$CARGO_HOME" \
 && rustc --version && cargo --version
