FROM caddy:2-alpine

# Copy the Caddy configuration
COPY docker/Caddyfile /etc/caddy/Caddyfile

# Copy the frontend static files
COPY frontend /srv