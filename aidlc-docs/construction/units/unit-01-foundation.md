# Unit 01: Foundation — mealwiki

- **Phase**: Construction
- **Status**: `Pending` (`Pending` | `In Progress` | `Done`)

## 1. 목표
- 프로젝트 기본 골격, 보안 강화된 `Dockerfile`/`docker-compose.yml`, `.env.example`, GitHub Actions CI(`.github/workflows/ci.yml`)를 홈서버 표준에 맞게 구성합니다.

## 2. 설계 체크포인트
- 포트 바인딩: `127.0.0.1:9004:<container_port>`
- GHCR 이미지: `ghcr.io/wingcraft-co/mealwiki:${IMAGE_TAG:-main}`
- `Dockerfile`에 `HEALTHCHECK` 포함
- `restart: unless-stopped`, `security_opt: ["no-new-privileges:true"]`, `deploy.resources.limits`

## 3. 구현 & 검증 체크리스트
- [ ] 기본 디렉토리/패키지 설정
- [ ] `Dockerfile` (`HEALTHCHECK` 포함) 작성
- [ ] `docker-compose.yml` (`127.0.0.1:9004` 바인딩) 작성
- [ ] `.github/workflows/ci.yml` (`verify` + `publish` `linux/amd64`, `provenance: false`) 작성
- [ ] `.env.example` 작성
- [ ] 로컬 빌드 및 기본 테스트 통과 확인
