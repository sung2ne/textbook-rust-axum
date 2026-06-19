use criterion::{black_box, criterion_group, criterion_main, Criterion};
use rustboard_api::service::PostService;
use rustboard_api::repository::fake::FakePostRepository;
use rustboard_domain::model::{Post, CursorParams};
use std::sync::Arc;
use chrono::Utc;
use uuid::Uuid;

fn create_test_posts(count: usize) -> Vec<Post> {
    (0..count)
        .map(|i| Post {
            id: Uuid::new_v4(),
            title: format!("게시글 {}", i),
            body: format!("본문 내용 {}번째", i),
            author_id: Uuid::new_v4(),
            author_name: "tester".to_string(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
            comment_count: 0,
        })
        .collect()
}

fn bench_list_posts(c: &mut Criterion) {
    let posts = create_test_posts(1000);
    let repo = Arc::new(FakePostRepository::with_posts(posts));
    let service = PostService::new(repo);

    c.bench_function("list_posts_1000", |b| {
        b.iter(|| {
            let params = CursorParams {
                cursor: None,
                limit: black_box(20),
            };
            // FakePostRepository는 동기이므로 block_on 사용
            tokio::runtime::Runtime::new()
                .unwrap()
                .block_on(service.list_posts(params))
        })
    });
}

fn bench_cursor_pagination(c: &mut Criterion) {
    let posts = create_test_posts(10_000);
    let repo = Arc::new(FakePostRepository::with_posts(posts));
    let service = PostService::new(repo);

    let rt = tokio::runtime::Runtime::new().unwrap();

    // 첫 페이지를 가져와서 cursor를 얻음
    let first_page = rt.block_on(service.list_posts(CursorParams {
        cursor: None,
        limit: 20,
    })).unwrap();
    let cursor = first_page.next_cursor.clone();

    c.bench_function("cursor_page_10k", |b| {
        b.iter(|| {
            let params = CursorParams {
                cursor: black_box(cursor.clone()),
                limit: 20,
            };
            rt.block_on(service.list_posts(params))
        })
    });
}

criterion_group!(benches, bench_list_posts, bench_cursor_pagination);
criterion_main!(benches);
