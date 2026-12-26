FROM python:3.14-alpine
WORKDIR /app
COPY requirements.txt .
# pip is only needed at build time
RUN apk upgrade --no-cache && pip install --no-cache-dir -r requirements.txt && pip uninstall -y pip
COPY . .
USER 10001
EXPOSE 8080
CMD ["gunicorn", "--bind", "0.0.0.0:8080", "--threads", "4", "--worker-tmp-dir", "/dev/shm", "app:app"]
