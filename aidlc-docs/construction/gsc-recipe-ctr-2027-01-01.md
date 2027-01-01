# GSC 검색 노출 및 클릭률 개선

## 화면에서 확인한 기준값

첨부 화면에 표시된 `에드워드리 신라면`, `에드워드 리 신라면`, `신라면 에드워드 리`, `에드워드 신라면`, `신라면 에드워드리`, `신라면 에드워드` 6개 행을 묶으면 81회 노출, 1회 클릭, CTR 1.23%다. 평균 순위는 각 행의 반올림된 수치를 노출로 가중하면 약 8.8위다. 집계 기간과 실제 노출 URL은 화면에서 확인할 수 없다.

| 검색 의도 | 확인한 페이지 | 이번 대응 |
| --- | --- | --- |
| 에드워드 리 신라면 재료·조리법 | `/recipes/edward-lee-shin-ramen` | 제목 첫머리에 검색어를 배치하고 치즈와 된장으로 변형을 밝힌다. 소개와 검색 설명에 15분, 2인분, 주요 재료와 장보기 목록을 넣는다. 기존 URL과 홈·레시피 목록에서 연결되는 링크를 활용한다. |
| 시오콘부 계란 2회 노출, 류수영 닭볶음 레시피 1회 노출 | `/recipes/yano-shiokonbu-egg`, `/recipes/ryu-manwon-dakbokkeumtang` | 제목에 레시피임을 명시하고 소개 문구에 인분, 조리 시간, 검색 의도에 맞는 재료를 담는다. 시오콘부 레시피의 배지와 본문에 표시되던 조리 시간 차이를 해소한다. |
| 상미식품 3회·6.7위, 오뚜기 냉동식품의 두 표기 합계 5회, 건국우유 종류 2회·10위 | `/factories/sangmi-food`, `/factories/ottogi-frozen`, `/factories/konkuk-dairy` | 검색어의 실제 랜딩 URL을 먼저 확인한다. 확인 후 제조사 이름, 식약처로 확인한 상품 종류, 대표 상품의 대조 링크를 첫 화면에 배치할 수 있다. 회사명만 찾는 사람과 제조사별 상품을 찾는 사람의 검색 목적을 구분한다. |
| 면사랑 및 면 사랑 합계 4회, 평균 순위 60위대 | `/factories/noodlelovers` | 양질의 제품 근거와 관련 품목에서의 내부 링크를 먼저 점검한다. 평균 노출 위치가 낮아 제목만 바꾼 뒤 CTR로 평가하기에는 표본이 작다. |

## 공유 크롤러 가이드 적용

수정 전 운영 `robots.txt`에는 `Google-Extended` 차단이나 Cloudflare가 덧붙인 규칙이 없었다. 기본 크롤러와 `Google-Extended` 모두에 공개 경로 허용, `/api/`, `/admin/`, `/private/` 크롤링 제한을 명시했다. 별도 규칙이 없는 AI 검색 봇은 기본 그룹을 따른다. `Google-Extended`는 Google의 모델 학습 및 일반 검색 외 일부 서비스에서 콘텐츠 사용을 제어한다. 일반 검색 노출과 CTR은 페이지와 검색어 단위로 측정한다. [Google-Extended 안내](https://developers.google.com/crawling/docs/google-extended) · [Cloudflare robots.txt 관리](https://developers.cloudflare.com/bots/additional-configurations/managed-robots-txt/)

크롤러 안내 규칙과 서버의 권한 검증은 독립적이다. 공개 페이지에서 봇에 대한 실제 차단이 확인되면 Cloudflare 이벤트에서 원인을 확인하고 공개 경로에 필요한 예외만 검토한다.

## 배포 후 측정

1. GSC 검색 실적에서 동일한 검색 유형, 날짜 길이, 국가와 기기를 사용한다. 에드워드 리 신라면 검색어를 정규식 `(에드워드\s*리?\s*신라면|신라면\s*에드워드\s*리?)`으로 묶고 **페이지** 탭에서 대상 URL의 실제 노출을 확인한다.
2. 대상 레시피 URL의 색인 상태와 재수집 시점을 확인한다. 재수집 이후 28일과 그 이전 28일을 비교한다. 기간 중 노출이 적으면 비교 기간을 늘린다. 검색 결과에 표시된 제목과 설명도 확인한다.
3. 노출과 평균 순위는 검색 가시성을, 클릭과 CTR은 결과에서의 반응을 판단하는 데 사용한다. 평균 순위와 기기 분포가 크게 달라졌다면 제목 효과의 비교 근거가 약해진다. 기준이 1클릭이므로 클릭 한두 건 변동은 방향을 판단할 자료로만 쓴다.

참고 자료는 [Google 제목 링크 가이드](https://developers.google.com/search/docs/appearance/title-link), [검색 결과 설명 가이드](https://developers.google.com/search/docs/appearance/snippet), [Search Console 실적 보고서](https://support.google.com/webmasters/answer/17010961), [농심 협업 발표](https://www.nongshim.com/newsroom/news/view?category=all&id=214&page=1)다.
