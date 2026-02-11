FROM node:20-bookworm-slim AS builder

WORKDIR /app

# Use Huawei Cloud npm mirror to improve install reliability/speed in CN networks.
RUN npm config set registry https://repo.huaweicloud.com/repository/npm/ \
    # Ensure tarballs are fetched from the configured registry even if the lockfile
    # contains dist URLs pointing at registry.npmjs.org.
    && npm config set replace-registry-host always

# Native deps for better-sqlite3 (node-gyp fallback) and some frontend deps.
RUN set -eux; \
    # Switch Debian apt sources to Tsinghua mirror (CN) for faster downloads.
    # Use http per request; apt still verifies packages via signatures.
    if [ -f /etc/apt/sources.list ]; then \
      sed -i -E \
        -e 's|https?://deb.debian.org|http://mirrors.tuna.tsinghua.edu.cn|g' \
        -e 's|https?://security.debian.org|http://mirrors.tuna.tsinghua.edu.cn|g' \
        /etc/apt/sources.list; \
    fi; \
    if [ -d /etc/apt/sources.list.d ]; then \
      find /etc/apt/sources.list.d -maxdepth 1 -type f -name '*.list' \
        -exec sed -i -E \
          -e 's|https?://deb.debian.org|http://mirrors.tuna.tsinghua.edu.cn|g' \
          -e 's|https?://security.debian.org|http://mirrors.tuna.tsinghua.edu.cn|g' \
          {} +; \
      find /etc/apt/sources.list.d -maxdepth 1 -type f -name '*.sources' \
        -exec sed -i -E \
          -e 's|https?://deb.debian.org|http://mirrors.tuna.tsinghua.edu.cn|g' \
          -e 's|https?://security.debian.org|http://mirrors.tuna.tsinghua.edu.cn|g' \
          {} +; \
    fi; \
    apt-get update \
    && apt-get install -y --no-install-recommends python3 make g++ \
    && rm -rf /var/lib/apt/lists/*

# Install backend deps (includes devDeps for building).
COPY package.json package-lock.json ./
RUN npm install --no-audit --no-fund

# Install frontend deps (kept only for build stage).
COPY frontend/package.json frontend/package-lock.json ./frontend/
RUN cd frontend && npm install --no-audit --no-fund

# Copy the rest of the source and build.
COPY . .

# Build Angular frontend -> copy to /app/public
RUN cd frontend && npm run build \
    && cd .. && npm run copy:frontend

# Build backend TypeScript -> /app/dist
RUN npm run build

# Keep only production deps for the runtime image.
RUN npm prune --omit=dev


FROM node:20-bookworm-slim AS runtime

WORKDIR /app
ENV NODE_ENV=production

# Data/logs live in Docker volumes mounted to /data and /logs.
# The app uses relative paths (./data, ./logs), so we symlink them.
RUN mkdir -p /data /logs

COPY --from=builder /app/package.json /app/package.json
COPY --from=builder /app/node_modules /app/node_modules
COPY --from=builder /app/dist /app/dist
COPY --from=builder /app/public /app/public

RUN ln -s /data /app/data \
    && ln -s /logs /app/logs

EXPOSE 3000

CMD ["node", "dist/index.js"]
