# Generated Rust gRPC libraries for CBWS

This repository contains the Rust crate `cbws-grpc`: the messages and the gRPC clients of the public CBWS APIs. A process generates it from the definitions in [cbws/protobufs](https://github.com/cbws/protobufs). Do not change the generated files by hand.

The crate uses [prost](https://crates.io/crates/prost) for the messages and [tonic](https://crates.io/crates/tonic) for the gRPC clients.

## Installation

To add the crate to your project, run this command:

```
cargo add cbws-grpc
```

Each API version is a module, for example `cbws_grpc::cbws::compute::v1alpha1`. The crate also contains the Google API types that the CBWS APIs use, for example `cbws_grpc::google::longrunning::Operation`. The well-known types, such as `Timestamp`, come from `prost-types`.

## Usage

The services accept gRPC with TLS on port 443, for example on `compute.cbws.cloud:443`. To connect with TLS, enable a TLS feature of tonic in your project, for example:

```
cargo add tonic --features tls-ring,tls-native-roots
```

Send an access token as the bearer token of each call:

```rust
use cbws_grpc::cbws::compute::v1alpha1::{
    compute_service_client::ComputeServiceClient, ListMachineTypesRequest,
};
use tonic::metadata::MetadataValue;
use tonic::transport::{Channel, ClientTlsConfig};
use tonic::Request;

let channel = Channel::from_static("https://compute.cbws.cloud")
    .tls_config(ClientTlsConfig::new().with_native_roots())?
    .connect()
    .await?;
let authorization: MetadataValue<_> = format!("Bearer {token}").parse()?;
let mut compute = ComputeServiceClient::with_interceptor(channel, move |mut request: Request<()>| {
    request.metadata_mut().insert("authorization", authorization.clone());
    Ok(request)
});
let response = compute
    .list_machine_types(ListMachineTypesRequest {
        parent: "zones/-".into(),
        ..Default::default()
    })
    .await?;
```

A method that takes long returns a `google::longrunning::Operation`. Its metadata and its response are an `Any`. Use `to_msg` to read the message that the `Any` holds:

```rust
use cbws_grpc::cbws::compute::v1alpha1::CreateMachineMetadata;

let metadata: CreateMachineMetadata = operation.metadata.unwrap().to_msg()?;
```

## Versions

The tags of this repository have the same version numbers as the tags of [cbws/protobufs](https://github.com/cbws/protobufs). Each commit names the commit of cbws/protobufs it was generated from.

## License

The crate is available under the Apache License, Version 2.0. Refer to the `LICENSE` file.
