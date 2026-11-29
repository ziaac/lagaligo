# frontrouter. Build context is the repository root.
# Dokploy: Dockerfile path codes/frontend/Dockerfile, context path ".", build stage "runtime".
# Node 26.13.1 is the current LTS ("Lithium", nodejs.org/dist/index.json, checked 2026-11-29).

FROM node:26.13.1-slim AS deps
WORKDIR /app
# Dependency layer: cached until package.json or the lock file change.
COPY codes/frontend/package.json codes/frontend/package-lock.json ./
RUN npm ci

FROM deps AS test
COPY codes/frontend/ ./
CMD ["sh", "-c", "npm run lint && npm run typecheck && npm test"]

FROM deps AS build
COPY codes/frontend/ ./
RUN npm run build

FROM node:26.13.1-slim AS prod-deps
WORKDIR /app
COPY codes/frontend/package.json codes/frontend/package-lock.json ./
RUN npm ci --omit=dev

FROM node:26.13.1-slim AS runtime
WORKDIR /app
ENV NODE_ENV=production PORT=3000
COPY --from=prod-deps /app/node_modules ./node_modules
COPY --from=build /app/build ./build
COPY codes/frontend/package.json ./
USER node
EXPOSE 3000
HEALTHCHECK --interval=15s --timeout=5s --start-period=15s --retries=3 \
  CMD ["node", "-e", "fetch('http://127.0.0.1:'+(process.env.PORT||3000)+'/en').then(r=>process.exit(r.ok?0:1)).catch(()=>process.exit(1))"]
CMD ["npm", "run", "start"]