FROM nginx:1.25-alpine

# Remove default nginx config
RUN rm /etc/nginx/conf.d/default.conf

# Copy custom nginx config
COPY nginx.conf /etc/nginx/conf.d/default.conf

# Copy static files to /admin/ subdirectory
COPY public/ /usr/share/nginx/html/admin/

EXPOSE 80

CMD ["nginx", "-g", "daemon off;"]
