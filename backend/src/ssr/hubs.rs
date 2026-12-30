use super::{detail, esc, field, home, page_of, path_for, section, text, IngredientMatch, Page};
use crate::{
    db::Prices,
    direction_c::{array, DATA},
};
use serde_json::{json, Value as V};
use std::collections::BTreeMap;

pub struct BrandSpec {
    pub slug: &'static str,
    pub name: &'static str,
    pub retailer: &'static str,
}

pub struct CategorySpec {
    pub slug: &'static str,
    pub label: &'static str,
    pub summary: &'static str,
}

pub const BRANDS: &[BrandSpec] = &[
    BrandSpec { slug: "gomgom", name: "곰곰", retailer: "쿠팡" },
    BrandSpec { slug: "yorihada", name: "요리하다", retailer: "롯데마트" },
    BrandSpec { slug: "youus", name: "유어스", retailer: "GS25" },
    BrandSpec { slug: "goodtoday", name: "오늘좋은", retailer: "롯데마트" },
    BrandSpec { slug: "peacock", name: "피코크", retailer: "이마트" },
    BrandSpec { slug: "nobrand", name: "노브랜드", retailer: "이마트" },
    BrandSpec { slug: "tamsaa", name: "탐사", retailer: "쿠팡" },
    BrandSpec { slug: "kirkland", name: "커클랜드", retailer: "코스트코" },
    BrandSpec { slug: "sevenselect", name: "세븐셀렉트", retailer: "세븐일레븐" },
    BrandSpec { slug: "heyroo", name: "헤이루", retailer: "CU" },
    BrandSpec { slug: "kf365", name: "KF365", retailer: "마켓컬리" },
];

pub const CATEGORIES: &[CategorySpec] = &[
    CategorySpec {
        slug: "meat",
        label: "햄 소시지 베이컨 떡갈비",
        summary: "가공육 자체상품과 같은 제조사 유명 브랜드 원재료 대조",
    },
    CategorySpec {
        slug: "meal",
        label: "만두 면류 밀키트 즉석조리",
        summary: "냉동만두와 간편식 자체상품 원재료 대조",
    },
    CategorySpec {
        slug: "dairy",
        label: "우유 치즈 요거트 두유",
        summary: "유제품 자체상품과 대기업 공장 원재료 대조",
    },
    CategorySpec {
        slug: "chicken",
        label: "치킨 너겟 생닭",
        summary: "냉동치킨과 닭고기 자체상품 원재료 대조",
    },
    CategorySpec {
        slug: "bakery",
        label: "빵 호빵 소스 베이커리",
        summary: "베이커리와 소스 자체상품 원재료 대조",
    },
    CategorySpec {
        slug: "drink",
        label: "탄산수 커피 주스 음료",
        summary: "음료 자체상품과 제조사 원재료 대조",
    },
];

struct BrandItem<'a> {
    factory_slug: &'a str,
    factory_name: &'a str,
    item: &'a V,
}

fn brand_items(brand_name: &str) -> Vec<BrandItem<'static>> {
    let mut rows = Vec::new();
    for fh in &DATA.factory_hubs {
        let factory_slug = text(fh, "slug");
        let factory_name = text(fh, "display_factory");
        for item in array(&fh["items"]) {
            if text(item, "pb_brand") == brand_name {
                rows.push(BrandItem {
                    factory_slug,
                    factory_name,
                    item,
                });
            }
        }
    }
    rows
}

fn with_schema(
    mut page: Page,
    base: &str,
    crumbs: Vec<(&str, String)>,
    faq_list: &[(String, String)],
) -> Page {
    let list: Vec<_> = crumbs
        .into_iter()
        .enumerate()
        .map(|(i, (name, path))| {
            json!({
                "@type": "ListItem",
                "position": i + 1,
                "name": name,
                "item": format!("{base}{path}")
            })
        })
        .collect();
    page.graph
        .push(json!({"@type": "BreadcrumbList", "itemListElement": list}));
    if !faq_list.is_empty() {
        let entities: Vec<_> = faq_list
            .iter()
            .map(|(q, a)| {
                json!({
                    "@type": "Question",
                    "name": q,
                    "acceptedAnswer": {"@type": "Answer", "text": a}
                })
            })
            .collect();
        page.graph
            .push(json!({"@type": "FAQPage", "mainEntity": entities}));
    }
    page
}

fn faq_section(faq_list: &[(String, String)]) -> String {
    if faq_list.is_empty() {
        return String::new();
    }
    let items = faq_list
        .iter()
        .enumerate()
        .map(|(i, (q, a))| {
            let open = if i == 0 { " open" } else { "" };
            format!(
                r#"<details class="mw-drawer mw-faq"{open}><summary><span class="mw-faq-badge" aria-hidden="true">Q</span><span class="mw-faq-q">{}</span></summary><div class="mw-faq-body"><p>{}</p></div></details>"#,
                esc(q),
                esc(a)
            )
        })
        .collect::<String>();
    section(
        "자주 묻는 질문",
        format!(r#"<div class="mw-faq-list">{items}</div>"#),
    )
}

pub fn brands_listing(base: &str) -> Page {
    let mut cards = String::new();
    for b in BRANDS {
        let rows = brand_items(b.name);
        let factories: BTreeMap<&str, usize> =
            rows.iter().fold(BTreeMap::new(), |mut acc, r| {
                *acc.entry(r.factory_name).or_insert(0) += 1;
                acc
            });
        let twins = rows
            .iter()
            .filter(|r| !text(r.item, "twin_slug").is_empty())
            .count();
        cards += &format!(
            r#"<a class="mw-card" href="/brands/{}"><div class="mw-card-top"><span class="mw-pill mw-pill-neutral">{}</span><span class="mw-pill mw-pill-green">{}종</span></div><h3 class="mw-card-title">{}</h3><p class="mw-card-meta">참여 제조사 {}곳, 1:1 원재료 대조 {}건</p></a>"#,
            b.slug,
            esc(b.retailer),
            rows.len(),
            esc(b.name),
            factories.len(),
            twins
        );
    }
    let body = format!(
        r#"<nav class="mw-crumb"><a href="/">홈</a> / 브랜드별 OEM</nav><section class="mw-hero-box"><span class="mw-eyebrow">유통사 자체상품 제조사 모음</span><h1 class="mw-h1">유통사 브랜드별 <mark>대기업 OEM 제조사</mark></h1><p class="mw-lead">쿠팡 곰곰, 이마트 노브랜드와 피코크, 코스트코 커클랜드, 롯데마트, 편의점, 마켓컬리 자체상품의 실제 제조원을 식약처 공공데이터로 모았습니다.</p></section>{}"#,
        section(
            &format!("브랜드 {}곳", BRANDS.len()),
            format!(r#"<div class="mw-grid-3">{cards}</div>"#)
        )
    );
    let page = page_of(
        "유통사 브랜드별 PB 제조사 및 대기업 OEM 총정리",
        "쿠팡 곰곰, 이마트 노브랜드, 피코크, 코스트코 커클랜드, 롯데마트 요리하다, GS25 유어스, CU 헤이루, 마켓컬리 KF365 제조사를 식약처 자료로 확인하세요.",
        body,
    );
    with_schema(
        page,
        base,
        vec![("홈", "/".into()), ("브랜드별 OEM", "/brands".into())],
        &[],
    )
}

pub fn brand_detail(slug: &str, base: &str) -> Option<Page> {
    let b = BRANDS.iter().find(|item| item.slug == slug)?;
    let rows = brand_items(b.name);
    let mut factories: BTreeMap<(&str, &str), usize> = BTreeMap::new();
    for r in &rows {
        *factories
            .entry((r.factory_slug, r.factory_name))
            .or_insert(0) += 1;
    }
    let mut factory_vec: Vec<_> = factories.into_iter().collect();
    factory_vec.sort_by(|a, c| c.1.cmp(&a.1).then_with(|| a.0 .1.cmp(c.0 .1)));
    let twin_count = rows
        .iter()
        .filter(|r| !text(r.item, "twin_slug").is_empty())
        .count();

    let mut body = format!(
        r#"<nav class="mw-crumb"><a href="/">홈</a> / <a href="/brands">브랜드별 OEM</a> / {}</nav><section class="mw-hero-box"><span class="mw-eyebrow">{} 자체상품 제조사</span><h1 class="mw-h1">{} {} <mark>제조사 및 OEM {}종</mark></h1><p class="mw-lead">식약처 품목보고번호 기준으로 확인된 {} {} 자체상품 {}종과 실제 제조공장 {}곳의 목록입니다.</p>{}<p class="mw-hero-note">같은 공장이어도 레시피와 배합 비율은 다를 수 있습니다.</p></section>"#,
        esc(b.name),
        esc(b.retailer),
        esc(b.retailer),
        esc(b.name),
        rows.len(),
        esc(b.retailer),
        esc(b.name),
        rows.len(),
        factory_vec.len(),
        home::kpis([
            ("등록 자체상품", format!("{}종", rows.len())),
            ("확인 제조공장", format!("{}곳", factory_vec.len())),
            ("1:1 원재료 대조", format!("{}건", twin_count)),
            ("유통사", b.retailer.into()),
        ])
    );

    let chips = factory_vec
        .iter()
        .map(|((fslug, fname), cnt)| {
            format!(
                r#"<a class="mw-fchip" href="/factories/{}">{} ({}종)</a>"#,
                esc(fslug),
                esc(fname),
                cnt
            )
        })
        .collect::<String>();
    body += &section(
        "주요 제조공장 바로가기",
        format!(r#"<div class="mw-filter-chips">{chips}</div>"#),
    );

    let table_html = detail::table(
        &["상품명", "제조공장", "식품유형", "소비기한", "1:1 원재료 대조"],
        rows.iter().map(|r| {
            let slug = field(r.item, "twin_slug");
            let matched = if slug.is_empty() {
                "1:1 비교 없음".into()
            } else {
                format!(
                    r#"<a href="/twins/{slug}">{} ({})</a>"#,
                    field(r.item, "twin_nb_name"),
                    IngredientMatch::from_pct(
                        r.item["twin_match_pct"].as_f64().unwrap_or_default()
                    )
                    .label()
                )
            };
            let name = format!(
                "{}<small class=\"mw-td-sub\">{}</small>",
                field(r.item, "display_name"),
                field(r.item, "report_no")
            );
            let factory_link = format!(
                r#"<a href="/factories/{}">{}</a>"#,
                esc(r.factory_slug),
                esc(r.factory_name)
            );
            (
                String::new(),
                vec![
                    name,
                    factory_link,
                    field(r.item, "product_type"),
                    field(r.item, "shelf_life"),
                    matched,
                ],
            )
        }),
    );
    body += &section(&format!("{} 등록 상품 대조표", esc(b.name)), table_html);

    let top_factories = factory_vec
        .iter()
        .take(3)
        .map(|((_, name), _)| *name)
        .collect::<Vec<_>>()
        .join(", ");
    let faq_list = vec![
        (
            format!("{} {} 제품은 어디서 제조하나요?", b.retailer, b.name),
            format!(
                "식약처 등록 자료 기준으로 {} 등 총 {}곳의 제조공장에서 생산되는 {}종 상품이 확인됩니다.",
                top_factories,
                factory_vec.len(),
                rows.len()
            ),
        ),
        (
            format!("{} {} 제품 중 유명 브랜드와 원재료가 같은 상품도 있나요?", b.retailer, b.name),
            format!(
                "현재 {}건의 1:1 원재료 대조 페이지를 제공하고 있으며, 표의 비교 링크에서 신고 원재료 일치 정도와 품목보고번호를 바로 확인할 수 있습니다.",
                twin_count
            ),
        ),
    ];
    body += &faq_section(&faq_list);

    let other_cards = BRANDS
        .iter()
        .filter(|other| other.slug != b.slug)
        .take(6)
        .map(|other| {
            format!(
                r#"<a class="mw-card" href="/brands/{}"><div class="mw-card-top"><span class="mw-pill mw-pill-neutral">{}</span></div><h3 class="mw-card-title">{} 제조사 목록</h3></a>"#,
                other.slug,
                esc(other.retailer),
                esc(other.name)
            )
        })
        .collect::<String>();
    body += &section(
        "다른 유통사 브랜드 제조사 보기",
        format!(r#"<div class="mw-grid-3">{other_cards}</div>"#),
    );

    let title = format!("{} {} 제조사 및 대기업 OEM 상품 {}종 목록", b.retailer, b.name, rows.len());
    let desc = format!(
        "{} {} 자체상품 {}종의 식약처 등록 제조사({} 등 {}곳)와 유명 브랜드 1:1 원재료 대조 결과입니다.",
        b.retailer,
        b.name,
        rows.len(),
        top_factories,
        factory_vec.len()
    );
    let page = page_of(&title, &desc, body);
    Some(with_schema(
        page,
        base,
        vec![
            ("홈", "/".into()),
            ("브랜드별 OEM", "/brands".into()),
            (b.name, format!("/brands/{}", b.slug)),
        ],
        &faq_list,
    ))
}

pub fn categories_listing(base: &str) -> Page {
    let mut cards = String::new();
    for c in CATEGORIES {
        let count = DATA
            .twins
            .iter()
            .filter(|t| text(t, "category_id") == c.slug)
            .count();
        cards += &format!(
            r#"<a class="mw-card" href="/categories/{}"><div class="mw-card-top"><span class="mw-pill mw-pill-green">원재료 대조 {}건</span></div><h3 class="mw-card-title">{}</h3><p class="mw-card-meta">{}</p></a>"#,
            c.slug,
            count,
            esc(c.label),
            esc(c.summary)
        );
    }
    let body = format!(
        r#"<nav class="mw-crumb"><a href="/">홈</a> / 품목별 비교</nav><section class="mw-hero-box"><span class="mw-eyebrow">장보기 품목별 원재료 대조</span><h1 class="mw-h1">품목별 <mark>같은 공장 대체품</mark> 모음</h1><p class="mw-lead">햄, 소시지, 만두, 우유, 치즈, 치킨, 음료 등 자주 사는 장보기 품목별로 대기업 제조사 대체품을 한눈에 비교합니다.</p></section>{}"#,
        section(
            "장보기 카테고리 6종",
            format!(r#"<div class="mw-grid-3">{cards}</div>"#)
        )
    );
    let page = page_of(
        "장보기 품목별 같은 공장 대체품 및 원재료 대조 모음",
        "햄, 소시지, 만두, 우유, 치즈, 치킨, 빵, 음료 등 장보기 품목별 유명 브랜드 대체품과 제조사 비교 모음입니다.",
        body,
    );
    with_schema(
        page,
        base,
        vec![("홈", "/".into()), ("품목별 비교", "/categories".into())],
        &[],
    )
}

pub fn category_detail(slug: &str, prices: &Prices, base: &str) -> Option<Page> {
    let c = CATEGORIES.iter().find(|item| item.slug == slug)?;
    let twins: Vec<V> = DATA
        .twins
        .iter()
        .filter(|t| text(t, "category_id") == c.slug)
        .cloned()
        .collect();
    let high_match = twins
        .iter()
        .filter(|t| t["match_pct"].as_f64().unwrap_or_default() >= 80.0)
        .count();

    let mut body = format!(
        r#"<nav class="mw-crumb"><a href="/">홈</a> / <a href="/categories">품목별 비교</a> / {}</nav><section class="mw-hero-box"><span class="mw-eyebrow">품목별 원재료 대조</span><h1 class="mw-h1">{} <mark>같은 공장 대체품 {}종</mark></h1><p class="mw-lead">{}. 식약처 품목보고번호와 신고 원재료 기준으로 정리했습니다.</p>{}<p class="mw-hero-note"><a href="/coupang/{}">쿠팡 {} 자체상품 대기업 공장 비율 보기 →</a></p></section>"#,
        esc(c.label),
        esc(c.label),
        twins.len(),
        esc(c.summary),
        home::kpis([
            ("원재료 대조", format!("{}건", twins.len())),
            ("원재료 대부분 일치 이상", format!("{}건", high_match)),
            ("쿠팡 카테고리 분석", "바로가기".into()),
            ("데이터 출처", "식약처 공공데이터".into()),
        ]),
        c.slug,
        esc(c.label)
    );
    body += &section("원재료 대조 목록", home::discovery_grid(&twins, prices));

    let faq_list = vec![
        (
            format!("{} 카테고리에서 같은 공장 대체품은 몇 종인가요?", c.label),
            format!(
                "현재 식약처 신고 원재료 기준으로 {}건의 1:1 대조가 등록되어 있으며, 그중 {}건은 주요 원재료가 대부분 일치합니다.",
                twins.len(),
                high_match
            ),
        ),
        (
            format!("{} 자체상품과 유명 브랜드는 맛이 완전히 같나요?", c.label),
            "제조원이 같더라도 원재료 배합 비율과 중량은 브랜드별로 다를 수 있으므로 각 상세 페이지의 공통 원재료와 차이 원재료를 함께 확인하세요.".into(),
        ),
    ];
    body += &faq_section(&faq_list);

    let title = format!("{} 대기업 OEM 제조사 및 원재료 대조 {}종", c.label, twins.len());
    let desc = format!(
        "{} ({}건 등록, 주요 원재료 대부분 일치 {}건). 식약처 공공데이터 기반 같은 공장 대체품 비교입니다.",
        c.summary,
        twins.len(),
        high_match
    );
    let page = page_of(&title, &desc, body);
    Some(with_schema(
        page,
        base,
        vec![
            ("홈", "/".into()),
            ("품목별 비교", "/categories".into()),
            (c.label, format!("/categories/{}", c.slug)),
        ],
        &faq_list,
    ))
}

pub fn bulk_listing(base: &str) -> Page {
    let count = DATA.bulk_items.len();
    let mut body = format!(
        r#"<nav class="mw-crumb"><a href="/">홈</a> / 업소용 대용량</nav><section class="mw-hero-box"><span class="mw-eyebrow">프랜차이즈 스타일 업소용 식자재</span><h1 class="mw-h1">프랜차이즈 업소용 <mark>원재료 및 단가 비교 {}종</mark></h1><p class="mw-lead">패스트푸드, 카페, 영화관 스타일의 업소용 대용량 식자재를 식약처 수입 등록 자료와 1인분 참고 단가로 정리했습니다.</p></section>"#,
        count
    );
    body += &section("업소용 대용량 목록", home::grid("bulk", &DATA.bulk_items));
    let faq_list = vec![
        (
            "업소용 대용량 식자재는 일반 매장 제품과 완전히 같은가요?".into(),
            "매장 전용 스펙과 시중 유통 업소용 제품은 중량이나 배합이 다를 수 있습니다. 각 페이지의 식약처 수입 등록 원재료와 사기 전 확인 안내를 참고하세요.".into(),
        ),
        (
            "업소용 식자재는 어디서 구매할 수 있나요?".into(),
            "각 상세 페이지에서 쿠팡 등 온라인 판매처 검색 링크와 1팩 참고 가격, 보관 팁을 함께 확인할 수 있습니다.".into(),
        ),
    ];
    body += &faq_section(&faq_list);

    let title = format!("프랜차이즈 업소용 대용량 식자재 원재료 및 단가 비교 {}종", count);
    let desc = format!(
        "맘스터치 스타일 감자튀김, 해쉬브라운, 버팔로윙, 크로플, 요거트볼 등 업소용 식자재 {}종의 식약처 등록 정보와 단가 비교입니다.",
        count
    );
    let page = page_of(&title, &desc, body);
    with_schema(
        page,
        base,
        vec![("홈", "/".into()), ("업소용 대용량", "/bulk".into())],
        &faq_list,
    )
}

pub fn sitemap_paths() -> Vec<String> {
    let mut paths = vec!["/brands".into(), "/categories".into(), "/bulk".into()];
    paths.extend(BRANDS.iter().map(|b| format!("/brands/{}", b.slug)));
    paths.extend(CATEGORIES.iter().map(|c| format!("/categories/{}", c.slug)));
    paths
}

pub fn llms_section(base: &str) -> String {
    let mut out = String::from("\n## 브랜드별 OEM 제조사\n");
    out += &format!("- [유통사 브랜드별 OEM 전체 보기]({base}/brands)\n");
    for b in BRANDS {
        out += &format!(
            "- [{} {} 제조사 목록]({base}/brands/{})\n",
            b.retailer, b.name, b.slug
        );
    }
    out += "\n## 품목별 원재료 대조\n";
    out += &format!("- [품목별 비교 전체 보기]({base}/categories)\n");
    for c in CATEGORIES {
        out += &format!("- [{}]({base}/categories/{})\n", c.label, c.slug);
    }
    out += &format!("\n## 업소용 대용량\n- [업소용 식자재 전체 보기]({base}/bulk)\n");
    for b in &DATA.bulk_items {
        out += &format!("- [{}]({base}{})\n", text(b, "title"), path_for("bulk", b));
    }
    out
}
