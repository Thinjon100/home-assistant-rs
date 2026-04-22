use async_stream::stream;
use futures::StreamExt;
use home_assistant_rs::computed;
use tokio::sync::mpsc;

#[tokio::test]
async fn test_computed_all_join_semantic() {
    let (tx1, mut rx1) = mpsc::channel::<i32>(10);
    let (tx2, mut rx2) = mpsc::channel::<i32>(10);

    let s1 = stream! {
        while let Some(v) = rx1.recv().await {
            yield v;
        }
    };
    let s2 = stream! {
        while let Some(v) = rx2.recv().await {
            yield v;
        }
    };

    let result_stream = computed!(s1, s2 => |v1, v2| Some(v1 + v2));
    tokio::pin!(result_stream);

    // 1. Send to only one stream
    tx1.send(10).await.unwrap();

    // The stream should NOT yield yet because it's an "All-Join" logic
    tokio::select! {
        _ = result_stream.next() => panic!("Stream yielded before all inputs were ready!"),
        _ = tokio::time::sleep(tokio::time::Duration::from_millis(50)) => {}
    }

    // 2. Send to the second stream
    tx2.send(20).await.unwrap();

    // Now it should yield 30
    let val = result_stream.next().await.unwrap();
    assert_eq!(val, 30);

    // 3. Update only one stream
    tx1.send(100).await.unwrap();
    let val = result_stream.next().await.unwrap();
    assert_eq!(val, 120); // 100 + 20
}

#[tokio::test]
async fn test_computed_closes_when_one_input_closes() {
    let (tx1, mut rx1) = mpsc::channel::<i32>(10);
    let (_tx2, mut rx2) = mpsc::channel::<i32>(10);

    let s1 = stream! {
        while let Some(v) = rx1.recv().await {
            yield v;
        }
    };
    let s2 = stream! {
        while let Some(v) = rx2.recv().await {
            yield v;
        }
    };

    let result_stream = computed!(s1, s2 => |v1, v2| Some(v1 + v2));
    tokio::pin!(result_stream);

    // Close s1
    drop(tx1);

    // The result stream should close
    assert!(result_stream.next().await.is_none());
}
