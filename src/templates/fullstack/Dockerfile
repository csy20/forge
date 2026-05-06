FROM node:20-alpine AS builder

WORKDIR /app

COPY package*.json ./
COPY client/package*.json client/
COPY server/package*.json server/
WORKDIR /app/client
RUN npm ci
COPY client/ .
RUN npm run build

WORKDIR /app/server
RUN npm ci
COPY server/ .
RUN npm run build

FROM node:20-alpine

WORKDIR /app
COPY --from=builder /app/server/dist ./server/dist
COPY --from=builder /app/server/package*.json ./server/
WORKDIR /app/server
RUN npm ci --only=production

EXPOSE 3000
CMD ["node", "dist/index.js"]