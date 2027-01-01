# MealWiki #5 변경 검증

| 확인 사항 | 결과 |
| --- | --- |
| 배포기 전체 회귀 테스트 | Linux 임시 디렉터리에서 `bash deployer/tests/run-tests.sh` 실행. 59개 통과. 실제 Docker 및 GitHub 호출은 모의 처리했다. |
| 제휴 설정 보존 | 저장소 파일과 충돌하는 운영본, 저장소에 없는 운영본, 첫 동기화의 기본본 생성 및 롤백을 검증했다. 다른 프로젝트는 기존 방식으로 파일을 동기화한다. |
| Compose | `docker compose -f - config --format json`으로 두 설정 파일의 읽기 전용 마운트와 `127.0.0.1` 바인딩을 확인했다. |
| 프런트엔드 | `npm run build` 통과. 배포 번들에 `.map` 파일 없음. |
| 백엔드 | `cargo test --locked --offline` 20개 통과. `/calculator`의 404, 홈 링크 제거, `/ledger`와 `/menus`의 200, 기존 공유 SSR 흐름, 레시피 제목과 설명, `robots.txt`를 검증했다. |
| 변경 파일 | 두 저장소에서 `git diff --check` 통과. |

운영 검증은 Gate 2 승인 후 진행한다. 배포기 갱신 전후 두 서버 설정의 체크섬을 비교하고, 컨테이너가 설정을 읽기 전용으로 마운트하는지 확인한다. 새 버전의 공개 헬스체크, `/calculator` 404, `/ledger`·`/menus` 200, 레시피의 제목·검색 설명과 `/robots.txt`를 확인한 뒤 #5에 결과와 후속 이슈를 기록한다.
