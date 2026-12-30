# Operations Runbook — mealwiki

## 1. 서비스 기본 정보
- **서버 경로**: `/srv/users/hyojin/mealwiki`
- **컨테이너/컴포즈**: `hyojin-mealwiki` (`docker compose` 기반)
- **로컬 바인딩**: `127.0.0.1:9004`
- **도메인**: `https://mealwiki.wingcraft.co` (`public`)
- **데이터 저장소**: `sqlite`

---

## 2. 일상 상태 점검 명령
```bash
cd /srv/users/hyojin/mealwiki
docker compose ps
docker compose logs --tail=100
home-deployer status
curl -fsSI https://mealwiki.wingcraft.co
```

---

## 3. 자동 배포 & 롤백
- **정상 배포**: `main` 머지 → GitHub Actions GHCR 푸시 → 5분 내 `home-deployer@hyojin` 자동 교체.
- **자동 롤백**: 컨테이너 `HEALTHCHECK`가 3분 내 `healthy`에 도달하지 못하면 `home-deployer`가 직전 SHA 이미지로 자동 복구 후 `deploy:failed` 이슈를 생성합니다.
- **비상 수동 작업 시**:
  ```bash
  sudo systemctl stop home-deployer@hyojin.timer
  # 수동 점검 / 복구 수행 후
  sudo systemctl start home-deployer@hyojin.timer
  ```
- **단일 파일 볼륨 마운트(`config/*.json:ro` 등) 교체 시 주의**:
  - 파일을 수동 교체했다면 inode 갱신을 위해 반드시 `docker compose restart` 후 컨테이너 내부 파일 해시를 확인하세요.

---

## 4. 백업 & 복구
- **DB 백업 대상 여부**: (`sqlite` — `linux-server-setting/db-backup` 등록 여부 기재)
- **복구 절차 요약**:
  -
