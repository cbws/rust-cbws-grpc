// @generated
/// Generated client implementations.
pub mod workload_identity_pool_service_client {
    #![allow(
        unused_variables,
        dead_code,
        missing_docs,
        clippy::wildcard_imports,
        clippy::let_unit_value,
    )]
    use tonic::codegen::*;
    use tonic::codegen::http::Uri;
    #[derive(Debug, Clone)]
    pub struct WorkloadIdentityPoolServiceClient<T> {
        inner: tonic::client::Grpc<T>,
    }
    impl WorkloadIdentityPoolServiceClient<tonic::transport::Channel> {
        /// Attempt to create a new client by connecting to a given endpoint.
        pub async fn connect<D>(dst: D) -> Result<Self, tonic::transport::Error>
        where
            D: TryInto<tonic::transport::Endpoint>,
            D::Error: Into<StdError>,
        {
            let conn = tonic::transport::Endpoint::new(dst)?.connect().await?;
            Ok(Self::new(conn))
        }
    }
    impl<T> WorkloadIdentityPoolServiceClient<T>
    where
        T: tonic::client::GrpcService<tonic::body::Body>,
        T::Error: Into<StdError>,
        T::ResponseBody: Body<Data = Bytes> + std::marker::Send + 'static,
        <T::ResponseBody as Body>::Error: Into<StdError> + std::marker::Send,
    {
        pub fn new(inner: T) -> Self {
            let inner = tonic::client::Grpc::new(inner);
            Self { inner }
        }
        pub fn with_origin(inner: T, origin: Uri) -> Self {
            let inner = tonic::client::Grpc::with_origin(inner, origin);
            Self { inner }
        }
        pub fn with_interceptor<F>(
            inner: T,
            interceptor: F,
        ) -> WorkloadIdentityPoolServiceClient<InterceptedService<T, F>>
        where
            F: tonic::service::Interceptor,
            T::ResponseBody: Default,
            T: tonic::codegen::Service<
                http::Request<tonic::body::Body>,
                Response = http::Response<
                    <T as tonic::client::GrpcService<tonic::body::Body>>::ResponseBody,
                >,
            >,
            <T as tonic::codegen::Service<
                http::Request<tonic::body::Body>,
            >>::Error: Into<StdError> + std::marker::Send + std::marker::Sync,
        {
            WorkloadIdentityPoolServiceClient::new(
                InterceptedService::new(inner, interceptor),
            )
        }
        /// Compress requests with the given encoding.
        ///
        /// This requires the server to support it otherwise it might respond with an
        /// error.
        #[must_use]
        pub fn send_compressed(mut self, encoding: CompressionEncoding) -> Self {
            self.inner = self.inner.send_compressed(encoding);
            self
        }
        /// Enable decompressing responses.
        #[must_use]
        pub fn accept_compressed(mut self, encoding: CompressionEncoding) -> Self {
            self.inner = self.inner.accept_compressed(encoding);
            self
        }
        /// Limits the maximum size of a decoded message.
        ///
        /// Default: `4MB`
        #[must_use]
        pub fn max_decoding_message_size(mut self, limit: usize) -> Self {
            self.inner = self.inner.max_decoding_message_size(limit);
            self
        }
        /// Limits the maximum size of an encoded message.
        ///
        /// Default: `usize::MAX`
        #[must_use]
        pub fn max_encoding_message_size(mut self, limit: usize) -> Self {
            self.inner = self.inner.max_encoding_message_size(limit);
            self
        }
        pub async fn list_workload_identity_pools(
            &mut self,
            request: impl tonic::IntoRequest<super::ListWorkloadIdentityPoolsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListWorkloadIdentityPoolsResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic_prost::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/cbws.sts.v1alpha1.WorkloadIdentityPoolService/ListWorkloadIdentityPools",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "cbws.sts.v1alpha1.WorkloadIdentityPoolService",
                        "ListWorkloadIdentityPools",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_workload_identity_pool(
            &mut self,
            request: impl tonic::IntoRequest<super::GetWorkloadIdentityPoolRequest>,
        ) -> std::result::Result<
            tonic::Response<super::WorkloadIdentityPool>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic_prost::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/cbws.sts.v1alpha1.WorkloadIdentityPoolService/GetWorkloadIdentityPool",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "cbws.sts.v1alpha1.WorkloadIdentityPoolService",
                        "GetWorkloadIdentityPool",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_workload_identity_pool(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateWorkloadIdentityPoolRequest>,
        ) -> std::result::Result<
            tonic::Response<super::WorkloadIdentityPool>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic_prost::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/cbws.sts.v1alpha1.WorkloadIdentityPoolService/CreateWorkloadIdentityPool",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "cbws.sts.v1alpha1.WorkloadIdentityPoolService",
                        "CreateWorkloadIdentityPool",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn update_workload_identity_pool(
            &mut self,
            request: impl tonic::IntoRequest<super::UpdateWorkloadIdentityPoolRequest>,
        ) -> std::result::Result<
            tonic::Response<super::WorkloadIdentityPool>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic_prost::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/cbws.sts.v1alpha1.WorkloadIdentityPoolService/UpdateWorkloadIdentityPool",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "cbws.sts.v1alpha1.WorkloadIdentityPoolService",
                        "UpdateWorkloadIdentityPool",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn delete_workload_identity_pool(
            &mut self,
            request: impl tonic::IntoRequest<super::DeleteWorkloadIdentityPoolRequest>,
        ) -> std::result::Result<
            tonic::Response<super::WorkloadIdentityPool>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic_prost::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/cbws.sts.v1alpha1.WorkloadIdentityPoolService/DeleteWorkloadIdentityPool",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "cbws.sts.v1alpha1.WorkloadIdentityPoolService",
                        "DeleteWorkloadIdentityPool",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn undelete_workload_identity_pool(
            &mut self,
            request: impl tonic::IntoRequest<super::UndeleteWorkloadIdentityPoolRequest>,
        ) -> std::result::Result<
            tonic::Response<super::WorkloadIdentityPool>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic_prost::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/cbws.sts.v1alpha1.WorkloadIdentityPoolService/UndeleteWorkloadIdentityPool",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "cbws.sts.v1alpha1.WorkloadIdentityPoolService",
                        "UndeleteWorkloadIdentityPool",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn list_workload_identity_providers(
            &mut self,
            request: impl tonic::IntoRequest<super::ListWorkloadIdentityProvidersRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListWorkloadIdentityProvidersResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic_prost::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/cbws.sts.v1alpha1.WorkloadIdentityPoolService/ListWorkloadIdentityProviders",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "cbws.sts.v1alpha1.WorkloadIdentityPoolService",
                        "ListWorkloadIdentityProviders",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_workload_identity_provider(
            &mut self,
            request: impl tonic::IntoRequest<super::GetWorkloadIdentityProviderRequest>,
        ) -> std::result::Result<
            tonic::Response<super::WorkloadIdentityProvider>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic_prost::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/cbws.sts.v1alpha1.WorkloadIdentityPoolService/GetWorkloadIdentityProvider",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "cbws.sts.v1alpha1.WorkloadIdentityPoolService",
                        "GetWorkloadIdentityProvider",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn create_workload_identity_provider(
            &mut self,
            request: impl tonic::IntoRequest<
                super::CreateWorkloadIdentityProviderRequest,
            >,
        ) -> std::result::Result<
            tonic::Response<super::WorkloadIdentityProvider>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic_prost::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/cbws.sts.v1alpha1.WorkloadIdentityPoolService/CreateWorkloadIdentityProvider",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "cbws.sts.v1alpha1.WorkloadIdentityPoolService",
                        "CreateWorkloadIdentityProvider",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn update_workload_identity_provider(
            &mut self,
            request: impl tonic::IntoRequest<
                super::UpdateWorkloadIdentityProviderRequest,
            >,
        ) -> std::result::Result<
            tonic::Response<super::WorkloadIdentityProvider>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic_prost::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/cbws.sts.v1alpha1.WorkloadIdentityPoolService/UpdateWorkloadIdentityProvider",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "cbws.sts.v1alpha1.WorkloadIdentityPoolService",
                        "UpdateWorkloadIdentityProvider",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn delete_workload_identity_provider(
            &mut self,
            request: impl tonic::IntoRequest<
                super::DeleteWorkloadIdentityProviderRequest,
            >,
        ) -> std::result::Result<
            tonic::Response<super::WorkloadIdentityProvider>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic_prost::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/cbws.sts.v1alpha1.WorkloadIdentityPoolService/DeleteWorkloadIdentityProvider",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "cbws.sts.v1alpha1.WorkloadIdentityPoolService",
                        "DeleteWorkloadIdentityProvider",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn undelete_workload_identity_provider(
            &mut self,
            request: impl tonic::IntoRequest<
                super::UndeleteWorkloadIdentityProviderRequest,
            >,
        ) -> std::result::Result<
            tonic::Response<super::WorkloadIdentityProvider>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic_prost::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/cbws.sts.v1alpha1.WorkloadIdentityPoolService/UndeleteWorkloadIdentityProvider",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "cbws.sts.v1alpha1.WorkloadIdentityPoolService",
                        "UndeleteWorkloadIdentityProvider",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
    }
}
/// Generated server implementations.
pub mod workload_identity_pool_service_server {
    #![allow(
        unused_variables,
        dead_code,
        missing_docs,
        clippy::wildcard_imports,
        clippy::let_unit_value,
    )]
    use tonic::codegen::*;
    /// Generated trait containing gRPC methods that should be implemented for use with WorkloadIdentityPoolServiceServer.
    #[async_trait]
    pub trait WorkloadIdentityPoolService: std::marker::Send + std::marker::Sync + 'static {
        async fn list_workload_identity_pools(
            &self,
            request: tonic::Request<super::ListWorkloadIdentityPoolsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListWorkloadIdentityPoolsResponse>,
            tonic::Status,
        >;
        async fn get_workload_identity_pool(
            &self,
            request: tonic::Request<super::GetWorkloadIdentityPoolRequest>,
        ) -> std::result::Result<
            tonic::Response<super::WorkloadIdentityPool>,
            tonic::Status,
        >;
        async fn create_workload_identity_pool(
            &self,
            request: tonic::Request<super::CreateWorkloadIdentityPoolRequest>,
        ) -> std::result::Result<
            tonic::Response<super::WorkloadIdentityPool>,
            tonic::Status,
        >;
        async fn update_workload_identity_pool(
            &self,
            request: tonic::Request<super::UpdateWorkloadIdentityPoolRequest>,
        ) -> std::result::Result<
            tonic::Response<super::WorkloadIdentityPool>,
            tonic::Status,
        >;
        async fn delete_workload_identity_pool(
            &self,
            request: tonic::Request<super::DeleteWorkloadIdentityPoolRequest>,
        ) -> std::result::Result<
            tonic::Response<super::WorkloadIdentityPool>,
            tonic::Status,
        >;
        async fn undelete_workload_identity_pool(
            &self,
            request: tonic::Request<super::UndeleteWorkloadIdentityPoolRequest>,
        ) -> std::result::Result<
            tonic::Response<super::WorkloadIdentityPool>,
            tonic::Status,
        >;
        async fn list_workload_identity_providers(
            &self,
            request: tonic::Request<super::ListWorkloadIdentityProvidersRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListWorkloadIdentityProvidersResponse>,
            tonic::Status,
        >;
        async fn get_workload_identity_provider(
            &self,
            request: tonic::Request<super::GetWorkloadIdentityProviderRequest>,
        ) -> std::result::Result<
            tonic::Response<super::WorkloadIdentityProvider>,
            tonic::Status,
        >;
        async fn create_workload_identity_provider(
            &self,
            request: tonic::Request<super::CreateWorkloadIdentityProviderRequest>,
        ) -> std::result::Result<
            tonic::Response<super::WorkloadIdentityProvider>,
            tonic::Status,
        >;
        async fn update_workload_identity_provider(
            &self,
            request: tonic::Request<super::UpdateWorkloadIdentityProviderRequest>,
        ) -> std::result::Result<
            tonic::Response<super::WorkloadIdentityProvider>,
            tonic::Status,
        >;
        async fn delete_workload_identity_provider(
            &self,
            request: tonic::Request<super::DeleteWorkloadIdentityProviderRequest>,
        ) -> std::result::Result<
            tonic::Response<super::WorkloadIdentityProvider>,
            tonic::Status,
        >;
        async fn undelete_workload_identity_provider(
            &self,
            request: tonic::Request<super::UndeleteWorkloadIdentityProviderRequest>,
        ) -> std::result::Result<
            tonic::Response<super::WorkloadIdentityProvider>,
            tonic::Status,
        >;
    }
    #[derive(Debug)]
    pub struct WorkloadIdentityPoolServiceServer<T> {
        inner: Arc<T>,
        accept_compression_encodings: EnabledCompressionEncodings,
        send_compression_encodings: EnabledCompressionEncodings,
        max_decoding_message_size: Option<usize>,
        max_encoding_message_size: Option<usize>,
    }
    impl<T> WorkloadIdentityPoolServiceServer<T> {
        pub fn new(inner: T) -> Self {
            Self::from_arc(Arc::new(inner))
        }
        pub fn from_arc(inner: Arc<T>) -> Self {
            Self {
                inner,
                accept_compression_encodings: Default::default(),
                send_compression_encodings: Default::default(),
                max_decoding_message_size: None,
                max_encoding_message_size: None,
            }
        }
        pub fn with_interceptor<F>(
            inner: T,
            interceptor: F,
        ) -> InterceptedService<Self, F>
        where
            F: tonic::service::Interceptor,
        {
            InterceptedService::new(Self::new(inner), interceptor)
        }
        /// Enable decompressing requests with the given encoding.
        #[must_use]
        pub fn accept_compressed(mut self, encoding: CompressionEncoding) -> Self {
            self.accept_compression_encodings.enable(encoding);
            self
        }
        /// Compress responses with the given encoding, if the client supports it.
        #[must_use]
        pub fn send_compressed(mut self, encoding: CompressionEncoding) -> Self {
            self.send_compression_encodings.enable(encoding);
            self
        }
        /// Limits the maximum size of a decoded message.
        ///
        /// Default: `4MB`
        #[must_use]
        pub fn max_decoding_message_size(mut self, limit: usize) -> Self {
            self.max_decoding_message_size = Some(limit);
            self
        }
        /// Limits the maximum size of an encoded message.
        ///
        /// Default: `usize::MAX`
        #[must_use]
        pub fn max_encoding_message_size(mut self, limit: usize) -> Self {
            self.max_encoding_message_size = Some(limit);
            self
        }
    }
    impl<T, B> tonic::codegen::Service<http::Request<B>>
    for WorkloadIdentityPoolServiceServer<T>
    where
        T: WorkloadIdentityPoolService,
        B: Body + std::marker::Send + 'static,
        B::Error: Into<StdError> + std::marker::Send + 'static,
    {
        type Response = http::Response<tonic::body::Body>;
        type Error = std::convert::Infallible;
        type Future = BoxFuture<Self::Response, Self::Error>;
        fn poll_ready(
            &mut self,
            _cx: &mut Context<'_>,
        ) -> Poll<std::result::Result<(), Self::Error>> {
            Poll::Ready(Ok(()))
        }
        fn call(&mut self, req: http::Request<B>) -> Self::Future {
            match req.uri().path() {
                "/cbws.sts.v1alpha1.WorkloadIdentityPoolService/ListWorkloadIdentityPools" => {
                    #[allow(non_camel_case_types)]
                    struct ListWorkloadIdentityPoolsSvc<T: WorkloadIdentityPoolService>(
                        pub Arc<T>,
                    );
                    impl<
                        T: WorkloadIdentityPoolService,
                    > tonic::server::UnaryService<
                        super::ListWorkloadIdentityPoolsRequest,
                    > for ListWorkloadIdentityPoolsSvc<T> {
                        type Response = super::ListWorkloadIdentityPoolsResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::ListWorkloadIdentityPoolsRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WorkloadIdentityPoolService>::list_workload_identity_pools(
                                        &inner,
                                        request,
                                    )
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = ListWorkloadIdentityPoolsSvc(inner);
                        let codec = tonic_prost::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/cbws.sts.v1alpha1.WorkloadIdentityPoolService/GetWorkloadIdentityPool" => {
                    #[allow(non_camel_case_types)]
                    struct GetWorkloadIdentityPoolSvc<T: WorkloadIdentityPoolService>(
                        pub Arc<T>,
                    );
                    impl<
                        T: WorkloadIdentityPoolService,
                    > tonic::server::UnaryService<super::GetWorkloadIdentityPoolRequest>
                    for GetWorkloadIdentityPoolSvc<T> {
                        type Response = super::WorkloadIdentityPool;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::GetWorkloadIdentityPoolRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WorkloadIdentityPoolService>::get_workload_identity_pool(
                                        &inner,
                                        request,
                                    )
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = GetWorkloadIdentityPoolSvc(inner);
                        let codec = tonic_prost::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/cbws.sts.v1alpha1.WorkloadIdentityPoolService/CreateWorkloadIdentityPool" => {
                    #[allow(non_camel_case_types)]
                    struct CreateWorkloadIdentityPoolSvc<T: WorkloadIdentityPoolService>(
                        pub Arc<T>,
                    );
                    impl<
                        T: WorkloadIdentityPoolService,
                    > tonic::server::UnaryService<
                        super::CreateWorkloadIdentityPoolRequest,
                    > for CreateWorkloadIdentityPoolSvc<T> {
                        type Response = super::WorkloadIdentityPool;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::CreateWorkloadIdentityPoolRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WorkloadIdentityPoolService>::create_workload_identity_pool(
                                        &inner,
                                        request,
                                    )
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = CreateWorkloadIdentityPoolSvc(inner);
                        let codec = tonic_prost::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/cbws.sts.v1alpha1.WorkloadIdentityPoolService/UpdateWorkloadIdentityPool" => {
                    #[allow(non_camel_case_types)]
                    struct UpdateWorkloadIdentityPoolSvc<T: WorkloadIdentityPoolService>(
                        pub Arc<T>,
                    );
                    impl<
                        T: WorkloadIdentityPoolService,
                    > tonic::server::UnaryService<
                        super::UpdateWorkloadIdentityPoolRequest,
                    > for UpdateWorkloadIdentityPoolSvc<T> {
                        type Response = super::WorkloadIdentityPool;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::UpdateWorkloadIdentityPoolRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WorkloadIdentityPoolService>::update_workload_identity_pool(
                                        &inner,
                                        request,
                                    )
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = UpdateWorkloadIdentityPoolSvc(inner);
                        let codec = tonic_prost::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/cbws.sts.v1alpha1.WorkloadIdentityPoolService/DeleteWorkloadIdentityPool" => {
                    #[allow(non_camel_case_types)]
                    struct DeleteWorkloadIdentityPoolSvc<T: WorkloadIdentityPoolService>(
                        pub Arc<T>,
                    );
                    impl<
                        T: WorkloadIdentityPoolService,
                    > tonic::server::UnaryService<
                        super::DeleteWorkloadIdentityPoolRequest,
                    > for DeleteWorkloadIdentityPoolSvc<T> {
                        type Response = super::WorkloadIdentityPool;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::DeleteWorkloadIdentityPoolRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WorkloadIdentityPoolService>::delete_workload_identity_pool(
                                        &inner,
                                        request,
                                    )
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = DeleteWorkloadIdentityPoolSvc(inner);
                        let codec = tonic_prost::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/cbws.sts.v1alpha1.WorkloadIdentityPoolService/UndeleteWorkloadIdentityPool" => {
                    #[allow(non_camel_case_types)]
                    struct UndeleteWorkloadIdentityPoolSvc<
                        T: WorkloadIdentityPoolService,
                    >(
                        pub Arc<T>,
                    );
                    impl<
                        T: WorkloadIdentityPoolService,
                    > tonic::server::UnaryService<
                        super::UndeleteWorkloadIdentityPoolRequest,
                    > for UndeleteWorkloadIdentityPoolSvc<T> {
                        type Response = super::WorkloadIdentityPool;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::UndeleteWorkloadIdentityPoolRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WorkloadIdentityPoolService>::undelete_workload_identity_pool(
                                        &inner,
                                        request,
                                    )
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = UndeleteWorkloadIdentityPoolSvc(inner);
                        let codec = tonic_prost::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/cbws.sts.v1alpha1.WorkloadIdentityPoolService/ListWorkloadIdentityProviders" => {
                    #[allow(non_camel_case_types)]
                    struct ListWorkloadIdentityProvidersSvc<
                        T: WorkloadIdentityPoolService,
                    >(
                        pub Arc<T>,
                    );
                    impl<
                        T: WorkloadIdentityPoolService,
                    > tonic::server::UnaryService<
                        super::ListWorkloadIdentityProvidersRequest,
                    > for ListWorkloadIdentityProvidersSvc<T> {
                        type Response = super::ListWorkloadIdentityProvidersResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::ListWorkloadIdentityProvidersRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WorkloadIdentityPoolService>::list_workload_identity_providers(
                                        &inner,
                                        request,
                                    )
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = ListWorkloadIdentityProvidersSvc(inner);
                        let codec = tonic_prost::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/cbws.sts.v1alpha1.WorkloadIdentityPoolService/GetWorkloadIdentityProvider" => {
                    #[allow(non_camel_case_types)]
                    struct GetWorkloadIdentityProviderSvc<
                        T: WorkloadIdentityPoolService,
                    >(
                        pub Arc<T>,
                    );
                    impl<
                        T: WorkloadIdentityPoolService,
                    > tonic::server::UnaryService<
                        super::GetWorkloadIdentityProviderRequest,
                    > for GetWorkloadIdentityProviderSvc<T> {
                        type Response = super::WorkloadIdentityProvider;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::GetWorkloadIdentityProviderRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WorkloadIdentityPoolService>::get_workload_identity_provider(
                                        &inner,
                                        request,
                                    )
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = GetWorkloadIdentityProviderSvc(inner);
                        let codec = tonic_prost::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/cbws.sts.v1alpha1.WorkloadIdentityPoolService/CreateWorkloadIdentityProvider" => {
                    #[allow(non_camel_case_types)]
                    struct CreateWorkloadIdentityProviderSvc<
                        T: WorkloadIdentityPoolService,
                    >(
                        pub Arc<T>,
                    );
                    impl<
                        T: WorkloadIdentityPoolService,
                    > tonic::server::UnaryService<
                        super::CreateWorkloadIdentityProviderRequest,
                    > for CreateWorkloadIdentityProviderSvc<T> {
                        type Response = super::WorkloadIdentityProvider;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::CreateWorkloadIdentityProviderRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WorkloadIdentityPoolService>::create_workload_identity_provider(
                                        &inner,
                                        request,
                                    )
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = CreateWorkloadIdentityProviderSvc(inner);
                        let codec = tonic_prost::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/cbws.sts.v1alpha1.WorkloadIdentityPoolService/UpdateWorkloadIdentityProvider" => {
                    #[allow(non_camel_case_types)]
                    struct UpdateWorkloadIdentityProviderSvc<
                        T: WorkloadIdentityPoolService,
                    >(
                        pub Arc<T>,
                    );
                    impl<
                        T: WorkloadIdentityPoolService,
                    > tonic::server::UnaryService<
                        super::UpdateWorkloadIdentityProviderRequest,
                    > for UpdateWorkloadIdentityProviderSvc<T> {
                        type Response = super::WorkloadIdentityProvider;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::UpdateWorkloadIdentityProviderRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WorkloadIdentityPoolService>::update_workload_identity_provider(
                                        &inner,
                                        request,
                                    )
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = UpdateWorkloadIdentityProviderSvc(inner);
                        let codec = tonic_prost::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/cbws.sts.v1alpha1.WorkloadIdentityPoolService/DeleteWorkloadIdentityProvider" => {
                    #[allow(non_camel_case_types)]
                    struct DeleteWorkloadIdentityProviderSvc<
                        T: WorkloadIdentityPoolService,
                    >(
                        pub Arc<T>,
                    );
                    impl<
                        T: WorkloadIdentityPoolService,
                    > tonic::server::UnaryService<
                        super::DeleteWorkloadIdentityProviderRequest,
                    > for DeleteWorkloadIdentityProviderSvc<T> {
                        type Response = super::WorkloadIdentityProvider;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::DeleteWorkloadIdentityProviderRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WorkloadIdentityPoolService>::delete_workload_identity_provider(
                                        &inner,
                                        request,
                                    )
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = DeleteWorkloadIdentityProviderSvc(inner);
                        let codec = tonic_prost::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/cbws.sts.v1alpha1.WorkloadIdentityPoolService/UndeleteWorkloadIdentityProvider" => {
                    #[allow(non_camel_case_types)]
                    struct UndeleteWorkloadIdentityProviderSvc<
                        T: WorkloadIdentityPoolService,
                    >(
                        pub Arc<T>,
                    );
                    impl<
                        T: WorkloadIdentityPoolService,
                    > tonic::server::UnaryService<
                        super::UndeleteWorkloadIdentityProviderRequest,
                    > for UndeleteWorkloadIdentityProviderSvc<T> {
                        type Response = super::WorkloadIdentityProvider;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::UndeleteWorkloadIdentityProviderRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as WorkloadIdentityPoolService>::undelete_workload_identity_provider(
                                        &inner,
                                        request,
                                    )
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = UndeleteWorkloadIdentityProviderSvc(inner);
                        let codec = tonic_prost::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                _ => {
                    Box::pin(async move {
                        let mut response = http::Response::new(
                            tonic::body::Body::default(),
                        );
                        let headers = response.headers_mut();
                        headers
                            .insert(
                                tonic::Status::GRPC_STATUS,
                                (tonic::Code::Unimplemented as i32).into(),
                            );
                        headers
                            .insert(
                                http::header::CONTENT_TYPE,
                                tonic::metadata::GRPC_CONTENT_TYPE,
                            );
                        Ok(response)
                    })
                }
            }
        }
    }
    impl<T> Clone for WorkloadIdentityPoolServiceServer<T> {
        fn clone(&self) -> Self {
            let inner = self.inner.clone();
            Self {
                inner,
                accept_compression_encodings: self.accept_compression_encodings,
                send_compression_encodings: self.send_compression_encodings,
                max_decoding_message_size: self.max_decoding_message_size,
                max_encoding_message_size: self.max_encoding_message_size,
            }
        }
    }
    /// Generated gRPC service name
    pub const SERVICE_NAME: &str = "cbws.sts.v1alpha1.WorkloadIdentityPoolService";
    impl<T> tonic::server::NamedService for WorkloadIdentityPoolServiceServer<T> {
        const NAME: &'static str = SERVICE_NAME;
    }
}
