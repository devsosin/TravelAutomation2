use std::{cmp::min, f32::consts::E};

use regex::Regex;

use crate::Post;

pub fn calculate_quality(post: Post) -> f32 {
    let mut score = 0.0;

    let title = post.title.trim();
    let html = post.content.trim();

    let re = Regex::new(r"<[^>]+>").unwrap();
    let text_content = re.replace(html, "");

    // ====================================================
    // 1. title score - 30점
    // ====================================================
    let mut title_score = 0;

    let target_themes = [
        "일정",
        "코스",
        "가볼만한 곳",
        "가볼만한곳",
        "예산",
        "경비",
        "맛집",
        "숙소",
        "호텔",
        "쇼핑",
        "선물",
    ];
    // 제목에 theme이 들어가있는지 확인 - 5점
    if target_themes.iter().any(|th| title.contains(th)) {
        title_score += 5;
    }

    let mut query = post.query;
    for theme in target_themes {
        query = query.replace("여행", "").replace(theme, "")
    }
    // theme 제거, 공백 구분해서 장소 정보 들어가있는지 확인 - 5점
    let place_tags: Vec<&str> = query.trim().split(" ").filter(|k| k.len() > 0).collect();
    if place_tags.iter().any(|place| title.contains(place)) {
        title_score += 5;
    }

    // 모든 키워드 다 들어가있는지? (추가점수)
    if title_score == 10 {
        title_score += 5;
    }

    // 키워드 관련도 - 10점
    let info_patterns = [
        r"\d+박", r"\d+일", "정리", "꿀팁", "비용", "가격", "위치", "후기",
    ];
    if info_patterns
        .map(|r| {
            let re = Regex::new(r).unwrap();
            if let Some(caps) = re.captures(title) {
                caps.len()
            } else {
                0
            }
        })
        .iter()
        .any(|i| *i > 0)
    {
        title_score += 10
    }

    // 길이 5점
    if 10 <= title.len() && title.len() <= 50 {
        title_score += 5;
    }

    score += title_score as f32;

    // ====================================================
    // 2. content score - 40점
    // ====================================================
    let mut content_score = 0;
    let re = Regex::new(r"<img[^>]+>").unwrap();
    let img_count = if let Some(caps) = re.captures(html) {
        caps.len()
    } else {
        0
    };

    if img_count >= 20 {
        content_score += 20;
    } else if img_count >= 15 {
        content_score += 15;
    } else if img_count >= 10 {
        content_score += 10;
    } else if img_count >= 5 {
        content_score += 5;
    }

    let text_len = text_content.len();
    if text_len >= 2000 {
        content_score += 20;
    } else if text_len >= 1500 {
        content_score += 15;
    } else if text_len >= 1000 {
        content_score += 10;
    } else if text_len >= 500 {
        content_score += 5;
    }

    score += content_score as f32;

    // ====================================================
    // 3. engagement score - 20점
    // ====================================================
    let likes = post.likes;
    let comments = post.comments;

    let raw_engagement = likes + comments * 2;

    let mut engagement_score = (raw_engagement as f32).log(E);

    if engagement_score >= 20.0 {
        engagement_score = 20.0;
    }

    score += engagement_score;

    // ====================================================
    // 4. hashtags score - 10점
    // ====================================================
    let hashtags = post.hashtags;
    let target_tags = [
        target_themes.to_vec(),
        place_tags,
        ["여행", "후기", "내돈내산"].to_vec(),
    ]
    .concat();

    let match_count: i32 = hashtags
        .iter()
        .map(|h| target_tags.iter().any(|tag| h.contains(tag)) as i32)
        .sum();

    score += min(10, match_count * 2) as f32;

    // ====================================================
    // 5. Penalty
    // ====================================================
    let ad_keywords = [
        "소정의 원고료",
        "업체로부터 제공",
        "제작비 지원",
        "원고료를 받아",
    ];
    let penalty = ad_keywords.iter().fold(0, |acc, ad_keyword| {
        acc + if text_content.contains(ad_keyword) {
            50
        } else {
            0
        }
    });
    score -= penalty as f32;

    score
}
