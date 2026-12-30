# mealwiki — AI-DLC Local Rules

이 프로젝트는 **홈서버 맞춤형 AI-DLC(AI-Driven Development Lifecycle)** 방법론으로 관리됩니다.

## 세션 시작 규칙
1. 작업을 시작하기 전에 반드시 `aidlc-docs/aidlc-state.md`를 읽어 현재 Phase, Depth, 진행 중인 Unit, 미완료 Gate를 확인합니다.
2. 요청 규모에 따라 Depth(`Express` / `Standard` / `Full`)를 먼저 안내하고, 모호한 요구사항은 코드 작성 전 질문으로 명확화합니다.
3. 각 Phase(Inception → Construction → Operations)가 끝나면 산출물과 검증 결과를 요약해 **사용자 승인(Gate 1/2/3)**을 받은 뒤 다음 단계로 넘어갑니다.
4. 중요한 결정·승인·교훈은 `aidlc-docs/audit.md`에 기록합니다.

## 프로젝트 메타데이터
- **Repository**: `wingcraft-co/mealwiki`
- **Owner / Host Path**: `hyojin` (`/srv/users/hyojin/mealwiki`)
- **Local Binding Port**: `127.0.0.1:9004`
- **Domain**: `mealwiki.wingcraft.co`
- **Access Policy**: `public`
- **Database**: `sqlite`

## 홈서버 필수 제약 (Non-Negotiable)
- `docker-compose.yml`: 반드시 `127.0.0.1:9004:<내부포트>` 바인딩 (`0.0.0.0` 금지), `image: ghcr.io/wingcraft-co/mealwiki:${IMAGE_TAG:-main}`, `restart: unless-stopped`, `security_opt: ["no-new-privileges:true"]`, `deploy.resources.limits` 설정.
- `Dockerfile`: `HEALTHCHECK` 필수 (`home-deployer` 롤백 판정 기준).
- `.github/workflows/ci.yml`: `verify`(빌드/테스트) + `publish`(`linux/amd64`, `provenance: false`, `:sha-...` & `:main` 태그 푸시).
- 비밀값: `.env`는 서버 전용(`chmod 600`), 로그·예외·커밋·GitHub 이슈에 키/토큰 출력 금지.
- 공개 웹 서비스인 경우: GA4/Clarity 형식 검증 및 빈값 미로드, `/robots.txt`·`/sitemap.xml`·`/llms.txt`, 제휴 링크 `rel="sponsored noopener noreferrer"`, `/privacy`·`/terms` 동기화 필수.

## 프로젝트 고유 규칙 & 학습 기록 (Project-Specific Learnings)
<!-- 작업 중 확정된 이 프로젝트만의 코딩 컨벤션이나 주의사항을 여기에 누적하세요. -->
- (초기화됨: 2026-12-30)
