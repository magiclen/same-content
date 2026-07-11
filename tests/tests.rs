use std::{fs::File, io::Cursor, path::Path};

use same_content::*;
#[cfg(feature = "tokio")]
use tokio::fs::File as AsyncFile;

#[test]
fn same_file() {
    let data_folder = Path::new("tests").join("data");

    let mut file_1 = File::open(data_folder.join("P1140310.jpg")).unwrap();
    let mut file_2 = File::open(data_folder.join("P1140558.jpg")).unwrap();

    assert!(!same_content_from_files(&mut file_1, &mut file_2).unwrap());
    assert!(
        same_content_from_files_with_buffer_size::<4096>(
            &mut File::open(data_folder.join("P1140310.jpg")).unwrap(),
            &mut file_1
        )
        .unwrap()
    );
    assert!(
        same_content_from_files(
            &mut File::open(data_folder.join("P1140558.jpg")).unwrap(),
            &mut file_2
        )
        .unwrap()
    );
}

#[test]
fn same_reader() {
    let mut reader_1 = Cursor::new(b"same content");
    let mut reader_2 = Cursor::new(b"same content");

    assert!(same_content_from_readers(&mut reader_1, &mut reader_2).unwrap());

    let mut reader_1 = Cursor::new(b"same content");
    let mut reader_2 = Cursor::new(b"different!!!");

    assert!(
        !same_content_from_readers_with_buffer_size::<4>(&mut reader_1, &mut reader_2).unwrap()
    );
}

#[cfg(feature = "tokio")]
#[tokio::test]
async fn same_file_async() {
    let data_folder = Path::new("tests").join("data");

    let mut file_1 = AsyncFile::open(data_folder.join("P1140310.jpg")).await.unwrap();
    let mut file_2 = AsyncFile::open(data_folder.join("P1140558.jpg")).await.unwrap();

    assert!(!same_content_from_files_async(&mut file_1, &mut file_2).await.unwrap());
    assert!(
        same_content_from_files_async_with_buffer_size::<4096>(
            &mut AsyncFile::open(data_folder.join("P1140310.jpg")).await.unwrap(),
            &mut file_1
        )
        .await
        .unwrap()
    );
    assert!(
        same_content_from_files_async(
            &mut AsyncFile::open(data_folder.join("P1140558.jpg")).await.unwrap(),
            &mut file_2
        )
        .await
        .unwrap()
    );
}
