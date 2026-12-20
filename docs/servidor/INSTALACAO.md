# Servidor SistemacRemote — instalação na DigitalOcean

Servidor ID (`hbbs`) e relay (`hbbr`) com a imagem oficial
`rustdesk/rustdesk-server`, sem modificações.

## 1. Criar o droplet (painel da DigitalOcean)

**Create → Droplets**

| Campo | Valor |
|-------|-------|
| Region | New York (NYC3) ou Atlanta (ATL1) |
| Image | Marketplace → **Docker** (Ubuntu 24.04), ou Ubuntu 24.04 LTS puro |
| Size | Basic → Regular → 1 vCPU / 1 GB / 25 GB (~US$ 6/mês) |
| Authentication | **SSH Key** (não usar senha) |
| Backups | recomendado (+20% no preço) |
| Hostname | `sistemac-remote` |

## 2. IP fixo

**Networking → Reserved IPs** → atribuir um Reserved IP ao droplet
`sistemac-remote`. Usar sempre esse IP daqui em diante.

## 3. Firewall

**Networking → Firewalls → Create Firewall** → nome `sistemac-remote`.

Regras de entrada (Inbound):

| Tipo | Protocolo | Portas | Origem |
|------|-----------|--------|--------|
| Custom | TCP | 21115-21117 | All IPv4, All IPv6 |
| Custom | UDP | 21116 | All IPv4, All IPv6 |
| SSH | TCP | 22 | **só o seu IP** |

Saída (Outbound): deixar o padrão (tudo liberado).
Em **Apply to Droplets**, escolher `sistemac-remote`.

## 4. DNS

No painel onde está o DNS do domínio da Sistemac, criar um registro:

```
Tipo: A    Nome: remote    Valor: <Reserved IP>    TTL: 3600
```

Resultado: `remote.<domínio-da-sistemac>` → IP do droplet.

## 5. Subir o servidor (via SSH)

```bash
ssh root@<Reserved IP>

# se escolheu Ubuntu puro em vez da imagem Docker:
curl -fsSL https://get.docker.com | sh

# a imagem Docker do Marketplace vem com o ufw ligado; liberar as portas:
ufw allow 21115:21117/tcp
ufw allow 21116/udp

mkdir -p /opt/sistemac-remote && cd /opt/sistemac-remote
# copiar para cá o docker-compose.yml desta pasta (scp ou colar com nano)
docker compose up -d
docker compose ps
```

## 6. Pegar a chave pública

```bash
cat /opt/sistemac-remote/data/id_ed25519.pub
```

Esse texto é a **chave pública**: vai embutida no cliente e pode ficar no
repositório. Enviar para o desenvolvedor.

**Nunca** compartilhar nem commitar `data/id_ed25519` (sem `.pub`), que é a
chave privada.

## 7. Backup das chaves

Copiar os dois arquivos para um lugar seguro fora do droplet:

```bash
scp root@<Reserved IP>:/opt/sistemac-remote/data/id_ed25519* .
```

Se forem perdidos, todo cliente instalado para de conectar até receber uma
versão nova com a chave nova. Para recriar o servidor, basta colocar esses
dois arquivos de volta em `data/` antes do `docker compose up -d`.

## 8. Testar antes do cliente personalizado

No RustDesk oficial, em duas máquinas (de preferência em redes diferentes):

**Configurações → Rede → Servidor ID/Relay**

* Servidor ID: `remote.<domínio-da-sistemac>`
* Servidor relay: `remote.<domínio-da-sistemac>`
* Key: o conteúdo de `id_ed25519.pub`

Conectar de uma máquina na outra. Se funcionar, o servidor está pronto.

## Manutenção

```bash
cd /opt/sistemac-remote
docker compose pull && docker compose up -d   # atualizar
docker compose logs -f hbbs                   # ver logs
```
