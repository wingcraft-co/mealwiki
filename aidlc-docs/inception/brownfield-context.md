# Brownfield Context — mealwiki

- **기준일**: `2026-12-30`
- **저장소**: `wingcraft-co/mealwiki` (`main` 브랜치, `home-deployer` 자동 배포 연동 완료)
- **운영 환경**: `hyojin` (`/srv/users/hyojin/mealwiki`), `127.0.0.1:9004` → `https://mealwiki.wingcraft.co` (공개 웹)
- **기술 스택**: Rust (`axum 0.8` + `sqlx` SQLite WAL) + React 19 / Vite 6 / Tailwind v4
- **현재 SEO/SSR 구조**:
  - `backend/src/ssr.rs`, `backend/src/ssr/{home,detail,recipes,policies}.rs`에서 모든 공개 경로를 서버 사이드 렌더링
  - `/robots.txt`, `/sitemap.xml` (총 148개 URL), `/llms.txt` 정상 제공
  - 카탈로그 시드(`backend/src/data/direction_c_seed.json`): `twins 77건`, `factory_hubs 39곳`, `coupang_categories 6개`, `bulk_items 12건`
- **테스트 불변 규칙 (`backend/src/direction_c_http_tests.rs`)**:
  - HTML 본문 내 가운뎃점(`\u{b7}`) 금지
  - 금지어(`100% 일치`, `mw-versus`, `>vs<`, `쌍둥이`, `족보`, `쟁여템`, `전수조사`) 미포함 검증
  - 모든 sitemap URL 200 OK 및 `application/ld+json` `@graph` 배열 검증
- **식별된 성장 병목 (#24)**:
  1. 색인 표면적(148개)이 대량 롱테일 pSEO 대비 작음
  2. `<title>`과 `<meta description>`이 실제 한국 소비자 검색어(`제조사`, `대체품`, `OEM`, `업소용`)와 괴리
  3. 상세 페이지 JSON-LD가 단순 `WebPage`만 출력 (`BreadcrumbList`, `FAQPage` 부재)
