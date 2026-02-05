mod quality;

use std::time::Duration;

use crawler::naver_blog::NaverBlogCralwer;
use repository::{
    article::{ArticleRepository, ArticleRepositoryImpl, model::NewArticleDetail},
    config::DatabaseServerConfig,
    crawl::CrawlCheckRepositoryImpl,
};
use tokio::time::sleep;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::quality::calculate_quality;

struct Post {
    query: String,
    title: String,
    content: String,
    hashtags: Vec<String>,
    likes: i32,
    comments: i32,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| format!("{}=debug", env!("CARGO_CRATE_NAME")).into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let db_config = DatabaseServerConfig::from_env();
    let pool = db_config.get_pool().await;

    let blog_crawler = NaverBlogCralwer::new();

    let article_repo = ArticleRepositoryImpl::new(pool.clone());
    let crawl_checker_repo = CrawlCheckRepositoryImpl::new(pool.clone());

    loop {
        let articles = article_repo.find_no_detail().await.unwrap();

        for article in articles.iter() {
            let post = blog_crawler
                .get_blog(
                    article.writer.as_ref().unwrap(),
                    article.article_id.as_ref().unwrap(),
                )
                .await
                .unwrap();

            let new_article_detail = NewArticleDetail::new(
                article.id,
                post.get_content(),
                &post.get_hashtags().join(","),
                post.get_likes() as _,
                post.get_comments() as _,
            );

            let post = Post {
                query: article.query.clone(),
                title: article.title.as_ref().unwrap().clone(),
                content: post.get_content().into(),
                hashtags: post.get_hashtags().clone(),
                likes: post.get_likes() as _,
                comments: post.get_comments() as _,
            };

            article_repo.save_detail(new_article_detail).await.ok();
            let quality = calculate_quality(post);
            article_repo.save_quality(article.id, quality).await.ok();
            article_repo.update_article(article.id).await.ok();

            sleep(Duration::from_millis(500)).await
        }

        if let Some(article) = articles.last() {
            let last_writed_at = article.writed_at.unwrap();
            crawl_checker_repo.update_detail(last_writed_at).await.ok();
        }

        if articles.len() < 20 {
            break;
        }
    }

    println!("Hello, world!");
}
