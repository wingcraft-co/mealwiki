# Launch & Operations Checklist — mealwiki

> `linux-server-setting/docs/09-launch-seo-analytics-and-ops-playbook.md` 기반 Gate 3 운영 체크리스트입니다.

- **Repository**: `wingcraft-co/mealwiki`
- **Owner / Path**: `hyojin` (`/srv/users/hyojin/mealwiki`)
- **Port / Domain**: `127.0.0.1:9004` / `mealwiki.wingcraft.co`
- **Access Policy**: `public`

---

## 1. CI/CD & `home-deployer` 합류
- [ ] `main` 푸시 후 GitHub Actions `verify` + `publish` 통과 확인
- [ ] GHCR 이미지(`ghcr.io/wingcraft-co/mealwiki:main`, `:sha-...`) 및 가시성(공개/비공개 pull) 확인
- [ ] 서버 `/etc/home-deployer/hyojin.conf`에 탭(TAB) 구분으로 등록
  ```text
  mealwiki	wingcraft-co/mealwiki	/srv/users/hyojin/mealwiki	hyojin-mealwiki	sqlite	-
  ```
- [ ] GitHub Fine-grained PAT(`github-token`) 대상 저장소에 `wingcraft-co/mealwiki` 추가 (`Contents: Read-only`, `Issues: Read and write`)
- [ ] `home-deployer init` (필요 시) 및 `sudo systemctl start home-deployer@hyojin.service` 확인
- [ ] `home-deployer status` 정상 및 `deploy:success` 이슈 생성 확인

## 2. 서버 `.env` & Cloudflare Tunnel / 보안
- [ ] 서버 `/srv/users/hyojin/mealwiki/.env` 설정 및 `chmod 600 .env` 확인
- [ ] Cloudflare Tunnel(`home-server`)에 `https://mealwiki.wingcraft.co` → `http://127.0.0.1:9004` 연결 및 `HTTPS 200` 확인
- [ ] **(부부/관리자 전용 시)** Cloudflare Access (이메일/Google OTP) 적용 및 미인증 차단 확인
- [ ] **(공개 서비스 시)** Cloudflare WAF/Rate Limit 점검

## 3. KPI 계측 (공개 서비스 시)
- [ ] GA4 속성·웹 스트림 생성 → `GA4_MEASUREMENT_ID` 서버 `.env` 반영
- [ ] Microsoft Clarity 프로젝트 생성 → `CLARITY_PROJECT_ID` 서버 `.env` 반영
- [ ] `curl -fsS https://mealwiki.wingcraft.co/api/bootstrap` (또는 설정 확인) + 광고 차단기 끈 시크릿 창에서 GA4 실시간 집계 확인

## 4. SEO & GEO (공개 서비스 시)
- [ ] `/robots.txt`, `/sitemap.xml`, `/llms.txt` 모두 `HTTPS 200` 및 올바른 Content-Type 확인
- [ ] Google Search Console (`wingcraft.co` 도메인 속성)에 `https://mealwiki.wingcraft.co/sitemap.xml` 제출
- [ ] 네이버 서치어드바이저 서브도메인 등록 + SSR `<meta name="naver-site-verification">` 확인 + 사이트맵 제출
- [ ] Cloudflare **AI Crawl Control**에서 검색·인용 봇(`OAI-SearchBot`, `ChatGPT-User`, `PerplexityBot`, `Claude-SearchBot`, `Googlebot` 등) 허용 및 Managed `robots.txt` Off 확인

## 5. 정책 · 제휴 · 브라우저 최종 검증
- [ ] `/privacy`, `/terms` 최신화 및 제휴 링크 `rel="sponsored noopener noreferrer"` + 대가성 고지 확인 (해당 시)
- [ ] 브라우저(`agent-browser` 등)로 핵심 페이지 검증:
  - [ ] 콘솔 에러 `0`건
  - [ ] PC / 모바일 가로 넘침 없음
  - [ ] 핵심 기능 정상 동작
- [ ] `linux-server-setting/docs/08-use-cases-and-service-catalog.md` 포트/서비스 목록 업데이트
