# Phonebook on Kubernetes

Two small Rust services and a MySQL database, packaged as containers and deployed with a Helm chart.

The application idea and the page design come from [Clarusway](https://clarusway.com) course material ([project.pdf](project.pdf)). The first version ran their Flask code. I rewrote both services in Rust and built the DevOps side: container images, Kubernetes objects, Helm chart, configuration, secrets and the test.

```mermaid
flowchart LR
  user([Browser]) -->|30001| web[webserver<br>add, update, delete]
  user -->|30002| search[resultserver<br>search]
  web --> db[(MySQL 8.4)]
  search --> db
  db --- pv[(Persistent volume)]
```

## What is inside

| Path | Content |
| --- | --- |
| `files_for_devops/phonebook` | Both services as one Rust project (axum, sqlx, askama) with one Dockerfile |
| `solution/phonebook-chart` | Helm chart: deployments, services, config maps, volume, optional Ingress |
| `solution/kind-config.yaml` | Local kind cluster with the two ports opened on 127.0.0.1 |
| `solution/smoke-test.sh` | Adds, searches, updates and deletes a record, and tries SQL injection |

- The images hold one binary and nothing else. Containers run as a non-root user with a read-only file system and no Linux capabilities.
- No password is stored in Git. The chart reads a Secret that you create. The web pods get only the application password, not the root password.
- All SQL uses query parameters. The connection to MySQL is encrypted, but the server certificate is not verified.

## Python and Rust compared

Same pages, same database, same test, measured on one laptop with Podman.

| | Flask version | Rust version |
| --- | --- | --- |
| Image size | 85 MB | 3.2 MB |
| Memory after 200 requests | 47 MB | 3 MB |
| Container start to first answer | about 0.65 s | about 0.33 s |

The start time includes about the same container setup time for both.

## Run it locally

You need Docker or Podman, kind, kubectl and Helm. With Podman, first run `export KIND_EXPERIMENTAL_PROVIDER=podman`.

```bash
export KUBECONFIG=$PWD/.kubeconfig
kind create cluster --name phonebook --config solution/kind-config.yaml

docker build --build-arg BIN=web -t localhost/phonebook-web:2.0 files_for_devops/phonebook
docker build --build-arg BIN=search -t localhost/phonebook-search:2.0 files_for_devops/phonebook
docker save -o web.tar localhost/phonebook-web:2.0
docker save -o search.tar localhost/phonebook-search:2.0
kind load image-archive web.tar --name phonebook
kind load image-archive search.tar --name phonebook

kubectl create secret generic mysql-secret --from-literal=MYSQL_ROOT_PASSWORD="$(openssl rand -hex 16)" --from-literal=MYSQL_PASSWORD="$(openssl rand -hex 16)"
helm install phonebook solution/phonebook-chart --wait --timeout 10m
bash solution/smoke-test.sh
```

Open http://127.0.0.1:30001 to edit records and http://127.0.0.1:30002 to search. The web pod may restart a few times until MySQL is ready.

Remove everything with `kind delete cluster --name phonebook`.

With an Ingress controller, add `--set ingress_class=<class>`. The web service is then on `/` and search on `/result`.

## Limits

- Tested on a local kind cluster in December 2026. The first version ran on AWS EC2. This version has not been tested on AWS.
- There is no login. Do not expose it to the internet.
- The volume is a `hostPath` on one node, so it fits a single-node cluster only.
- MySQL moved from 5.7 to 8.4. A 5.7 data directory cannot be reused directly, start with an empty volume.
