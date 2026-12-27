# The chat server, with its web page. Used by render.yaml.
FROM rust:1-slim AS build
WORKDIR /code
COPY . .
RUN cargo build --profile server --package chat-server

FROM debian:stable-slim
WORKDIR /palabre
COPY --from=build /code/target/server/chat-server .
COPY chat/page page
ENV PALABRE_PAGE=page PORT=10000
USER nobody
CMD ["./chat-server"]
