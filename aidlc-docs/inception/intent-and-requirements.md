# Intent & Requirements — mealwiki SEO/GEO Growth (Phase 1)

- **관련 이슈**: #24 (마스터 성장 전략), #25 (Phase 1 실행 이슈)
- **적용 모드**: `AI-DLC Standard (Brownfield)` + `Ponytail Full (최소 변경)`

## 1. 목표
기존 148개 SSR 페이지의 코드만 최소한으로 수정하여 **검색 클릭률(CTR)**과 **구글/네이버/AI 검색(GEO) 스니펫 인용률**을 즉시 개선한다.

## 2. 범위 (In Scope)
1. **검색 쿼리형 `<title>` 개선** (`backend/src/ssr.rs`)
   - `twins`: `{pb_name} 제조사 및 원재료 비교 ({nb_name} 같은 공장 대체품)`
   - `factories`: `{display_factory} OEM 제조 자체상품 목록`
   - `bulk`: `{title} 업소용 원재료 및 단가 비교`
2. **`<meta description>` 보강** (`backend/src/ssr/detail.rs`)
   - `factories`: 단순 공장명 대신 `제조사별 자체상품 N종, 쿠팡 상품 M종, 식약처 신고 원재료 대조` 요약
   - `twins` / `bulk`: 기존 `verdict` / `pack_headline` 유지하되 빈값 방어
3. **JSON-LD 구조화 데이터 보강 + 본문 FAQ 아코디언** (`backend/src/ssr.rs`, `backend/src/ssr/detail.rs`)
   - 모든 상세 페이지 `@graph`에 `BreadcrumbList` 추가
   - `twins`, `factories`, `bulk` 상세 페이지에 실제 검색 질문 기반 `FAQPage` JSON-LD + 본문 `<details>` FAQ 2~3개 자동 생성
4. **자동 테스트 보강** (`backend/src/direction_c_http_tests.rs`)
   - 기존 불변 규칙(`\u{b7}` 금지, 금지어 체크, 148개 URL 200 OK) 전수 통과
   - 신규 타이틀, `BreadcrumbList`, `FAQPage` JSON-LD 출력 검증 추가

## 3. 범위 제외 (Out of Scope — Phase 2+로 분리)
- 시드 데이터(`direction_c_seed.json`) 확장 (노브랜드/커클랜드/컬리/업소용 50종 추가)
- 신규 라우트(`/retailers/{slug}`, `/guides/{topic}`) 신설
- 프론트엔드 CSS/레이아웃 전면 개편

## 4. 수용 기준 (Acceptance Criteria)
- [ ] `cargo test` 전수 통과
- [ ] `/twins/{slug}`, `/factories/{slug}`, `/bulk/{slug}`에 검색형 `<title>`, `BreadcrumbList`, `FAQPage` JSON-LD 및 본문 FAQ 포함
- [ ] 전체 148개 sitemap URL 200 OK 및 금지 문자(`\u{b7}` 등) 0건
