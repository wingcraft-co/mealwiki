# AI-DLC State — mealwiki

> 이 파일은 `mealwiki`의 AI-DLC 진행 상태 단일 기준(SSOT)입니다. 세션 시작 시 가장 먼저 읽고, 단계/Unit/Gate 상태가 바뀔 때마다 즉시 갱신합니다.

## 1. 프로젝트 메타데이터
- **Project**: `mealwiki`
- **Repository**: `wingcraft-co/mealwiki`
- **Mode**: `brownfield` (`greenfield` | `brownfield`)
- **Current Depth**: `standard` (`express` | `standard` | `full`)
- **Owner / Server Path**: `hyojin` (`/srv/users/hyojin/mealwiki`)
- **Port**: `127.0.0.1:9004`
- **Domain**: `mealwiki.wingcraft.co`
- **Access Policy**: `public` (`public` | `cloudflare-access`)
- **Database**: `sqlite` (`none` | `sqlite` | `postgres`)
- **Active Issues**: `#24` (마스터 성장 전략), `#25` (Phase 1 SSR SEO/GEO)
- **Last Updated**: `2026-12-30`

---

## 2. 현재 상태

- **#5 마무리 (Standard)**: **Gate 2 승인**, Operations 진행 중. `home-deployer`를 서버에 먼저 설치한 뒤 MealWiki를 배포하고 제휴 파일과 서비스 응답을 검증한다. [작업 계획](inception/issue-05-closeout-plan.md) · [검증 결과](construction/issue-05-verification.md) · [#32](https://github.com/wingcraft-co/mealwiki/issues/32) · [#33](https://github.com/wingcraft-co/mealwiki/issues/33)
- **GSC 레시피 개선 (Express)**: 기존 레시피 세 페이지의 검색 제목·설명과 `robots.txt` 규칙을 보강했다. [GSC 기준값과 배포 후 측정 방법](construction/gsc-recipe-ctr-2027-01-01.md)

### SEO/GEO Phase 1
- **Active Phase**: `Operations` (`Inception` | `Construction` | `Operations` | `Completed`)
- **Current Stage**: `PR & CI Deployment`
- **Status**: `In Progress` (`In Progress` | `Awaiting Gate 1` | `Awaiting Gate 2` | `Awaiting Gate 3` | `Blocked` | `Completed`)
- **Next Action**: PR 머지 → CI (`verify` + `publish`) → `home-deployer` 자동 배포 및 운영 검증 후 Gate 3 승인

---

## 3. Phase & Gate 체크리스트

### Phase 1: Inception
- [x] Brownfield 역분석 (`inception/brownfield-context.md`)
- [x] 요구사항 명확화 & `inception/intent-and-requirements.md` 작성
- [x] 아키텍처·인프라·Units 계획 & `inception/architecture-and-plan.md` 작성
- [x] **Gate 1 승인** (요구사항·아키텍처·Ponytail 최소 변경 범위 승인)

### Phase 2: Construction
- [x] Unit 01: 검색 쿼리형 SSR 타이틀·메타·FAQ/Breadcrumb 스키마 구현 (#25)
- [x] 빌드·테스트·홈서버 보안/NFR 검증 (`construction/build-and-test-report.md`)
- [x] **Gate 2 승인** (빌드/테스트 통과 및 보안/NFR 체크 승인)

### Phase 3: Operations
- [ ] PR 머지 → CI (`verify` + `publish`) → `home-deployer` 자동 배포 확인 (`operations/launch-checklist.md`)
- [ ] 운영 HTTPS 200, `/sitemap.xml`, `/llms.txt`, JSON-LD 및 콘솔 에러 0건 확인 (`operations/runbook.md`)
- [ ] **Gate 3 승인** (운영 인수 완료 및 회고 기록)
