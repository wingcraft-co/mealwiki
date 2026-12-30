# Architecture & Plan — mealwiki SEO/GEO Growth (Phase 1)

## 1. 아키텍처 원칙 (Ponytail Full)
- 새 의존성, 새 라우트, DB 스키마 변경, 프론트엔드 빌드 변경 없음.
- 기존 SSR 파이프라인(`backend/src/ssr.rs` → `backend/src/ssr/detail.rs`)의 기존 헬퍼와 CSS 클래스(`mw-sec`, `mw-drawer`)를 그대로 재사용해 최소 diff로 구현.

## 2. 수정 대상 파일
| 파일 | 변경 내용 |
| :--- | :--- |
| `backend/src/ssr.rs` | `title()` 검색 쿼리형 포맷 갱신 (`twins`, `factories`, `bulk`), `page_of` / `Page.graph` 확장 지원 |
| `backend/src/ssr/detail.rs` | `build()`에서 `BreadcrumbList` + `FAQPage` JSON-LD 생성, 본문 FAQ 섹션(`mw-drawer` 재사용) 추가, `factories` description 보강 |
| `backend/src/direction_c_http_tests.rs` | `BreadcrumbList`, `FAQPage`, 검색 쿼리형 `<title>` 검증 추가 |

## 3. Units of Work (실행 단위)
- **Unit 01 (`unit-01-seo-ssr-schema`)**: SSR 타이틀·메타·`BreadcrumbList`·`FAQPage` 구현 및 `cargo test` 검증 (#25)
- *(향후 Phase 2 별도 이슈)*: 시드 데이터 확장(노브랜드/커클랜드/컬리/업소용) 및 유통사/에버그린 허브 페이지 추가

## 4. 배포 및 NFR 영향
- Rust 백엔드 단일 바이너리 변경만 포함 (`Dockerfile`, `docker-compose.yml`, `.env`, 포트 `127.0.0.1:9004` 변경 없음).
- `main` 머지 시 기존 `.github/workflows/ci.yml` → GHCR → `home-deployer`로 5분 내 자동 배포.
