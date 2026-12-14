use crate::{ForyRequestBuilder, ForyResponse};
use deboa::{
    errors::{ContentError, DeboaError},
    request::post,
    response::DeboaResponse,
};
use fory::{Fory, ForyStruct};
use http::{HeaderValue, header};
use http_body_util::BodyExt;

#[derive(Debug, PartialEq, ForyStruct)]
struct Person {
    name: String,
    age: u8,
}

fn registered_fory() -> Fory {
    let mut fory = Fory::default();
    fory.register::<Person>(1)
        .unwrap();
    fory
}

fn person() -> Person {
    Person { name: "John Doe".to_owned(), age: 30 }
}

#[tokio::test]
async fn request_body_is_serialized_and_sets_fory_content_type() {
    let fory = registered_fory();
    let expected_body = fory
        .serialize(&person())
        .unwrap();

    let request = post("http://localhost/posts")
        .unwrap()
        .body_as_fory(&fory, person())
        .unwrap()
        .build()
        .unwrap()
        .body();

    assert_eq!(
        request
            .headers()
            .get(header::CONTENT_TYPE),
        Some(&HeaderValue::from_static("application/fory"))
    );
    assert_eq!(
        request
            .into_body()
            .collect()
            .await
            .unwrap()
            .to_bytes(),
        expected_body
    );
}

#[test]
fn request_serialization_errors_are_returned_as_content_errors() {
    let error = post("http://localhost/posts")
        .unwrap()
        .body_as_fory(&Fory::default(), person())
        .err()
        .unwrap();

    assert!(matches!(error, DeboaError::Content(ContentError::Serialization { .. })));
}

#[tokio::test]
async fn response_body_is_deserialized() {
    let fory = registered_fory();
    let expected = person();
    let body = fory
        .serialize(&expected)
        .unwrap();
    let response = DeboaResponse::builder()
        .body(body)
        .build();

    let actual: Person = response
        .body_as_fory(&fory)
        .await
        .unwrap();

    assert_eq!(actual, expected);
}

#[tokio::test]
async fn response_deserialization_errors_are_returned_as_content_errors() {
    let response = DeboaResponse::builder()
        .body(vec![0, 1, 2])
        .build();

    let error = response
        .body_as_fory::<Person>(&registered_fory())
        .await
        .unwrap_err();

    assert!(matches!(error, DeboaError::Content(ContentError::Deserialization { .. })));
}
