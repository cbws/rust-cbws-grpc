// @generated
/// Generated client implementations.
pub mod vpc_service_client {
    #![allow(
        unused_variables,
        dead_code,
        missing_docs,
        clippy::wildcard_imports,
        clippy::let_unit_value,
    )]
    use tonic::codegen::*;
    use tonic::codegen::http::Uri;
    /** Manages VPCs, the private networks and subnets inside them, and ports on
 those networks.

 Every call that changes something needs an `Idempotency-Key` request
 header that holds a UUID. Send the same key again to retry a call safely:
 the retry returns the operation of the first call instead of repeating the
 change. A call without the header fails with INVALID_ARGUMENT.

 Those calls return a `google.longrunning.Operation`. The work is done
 before the call returns, so the operation is always already done. The
 operation can be read again from the `google.longrunning.Operations`
 service on the same host.
*/
    #[derive(Debug, Clone)]
    pub struct VpcServiceClient<T> {
        inner: tonic::client::Grpc<T>,
    }
    impl VpcServiceClient<tonic::transport::Channel> {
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
    impl<T> VpcServiceClient<T>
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
        ) -> VpcServiceClient<InterceptedService<T, F>>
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
            VpcServiceClient::new(InterceptedService::new(inner, interceptor))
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
        pub async fn list_vpcs(
            &mut self,
            request: impl tonic::IntoRequest<super::ListVpcsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListVpcsResponse>,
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
                "/cbws.vpc.v1alpha1.VpcService/ListVpcs",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(GrpcMethod::new("cbws.vpc.v1alpha1.VpcService", "ListVpcs"));
            self.inner.unary(req, path, codec).await
        }
        /** Gets a VPC. Requires `vpc.cbws.cloud/Vpc/get` on the VPC.
*/
        pub async fn get_vpc(
            &mut self,
            request: impl tonic::IntoRequest<super::GetVpcRequest>,
        ) -> std::result::Result<tonic::Response<super::Vpc>, tonic::Status> {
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
                "/cbws.vpc.v1alpha1.VpcService/GetVpc",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(GrpcMethod::new("cbws.vpc.v1alpha1.VpcService", "GetVpc"));
            self.inner.unary(req, path, codec).await
        }
        /** Deletes a VPC. Requires `vpc.cbws.cloud/Vpc/delete` on the VPC.

 A VPC that still has private networks cannot be deleted: the call fails
 with FAILED_PRECONDITION and names them. Delete them first.
*/
        pub async fn delete_vpc(
            &mut self,
            request: impl tonic::IntoRequest<super::DeleteVpcRequest>,
        ) -> std::result::Result<
            tonic::Response<super::super::super::super::google::longrunning::Operation>,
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
                "/cbws.vpc.v1alpha1.VpcService/DeleteVpc",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(GrpcMethod::new("cbws.vpc.v1alpha1.VpcService", "DeleteVpc"));
            self.inner.unary(req, path, codec).await
        }
        /** Lists the private networks of a VPC. Requires
 `vpc.cbws.cloud/PrivateNetwork/list` on the VPC.
*/
        pub async fn list_private_networks(
            &mut self,
            request: impl tonic::IntoRequest<super::ListPrivateNetworksRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListPrivateNetworksResponse>,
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
                "/cbws.vpc.v1alpha1.VpcService/ListPrivateNetworks",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "cbws.vpc.v1alpha1.VpcService",
                        "ListPrivateNetworks",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        /** Gets a private network. Requires `vpc.cbws.cloud/PrivateNetwork/get` on
 the private network.
*/
        pub async fn get_private_network(
            &mut self,
            request: impl tonic::IntoRequest<super::GetPrivateNetworkRequest>,
        ) -> std::result::Result<tonic::Response<super::PrivateNetwork>, tonic::Status> {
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
                "/cbws.vpc.v1alpha1.VpcService/GetPrivateNetwork",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new("cbws.vpc.v1alpha1.VpcService", "GetPrivateNetwork"),
                );
            self.inner.unary(req, path, codec).await
        }
        /** Deletes a private network. Requires
 `vpc.cbws.cloud/PrivateNetwork/delete` on the private network.
*/
        pub async fn delete_private_network(
            &mut self,
            request: impl tonic::IntoRequest<super::DeletePrivateNetworkRequest>,
        ) -> std::result::Result<
            tonic::Response<super::super::super::super::google::longrunning::Operation>,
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
                "/cbws.vpc.v1alpha1.VpcService/DeletePrivateNetwork",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "cbws.vpc.v1alpha1.VpcService",
                        "DeletePrivateNetwork",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        /** Lists the subnets of a private network. Requires
 `vpc.cbws.cloud/Subnet/list` on the private network.
*/
        pub async fn list_subnets(
            &mut self,
            request: impl tonic::IntoRequest<super::ListSubnetsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListSubnetsResponse>,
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
                "/cbws.vpc.v1alpha1.VpcService/ListSubnets",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(GrpcMethod::new("cbws.vpc.v1alpha1.VpcService", "ListSubnets"));
            self.inner.unary(req, path, codec).await
        }
        /** Gets a subnet. Requires `vpc.cbws.cloud/Subnet/get` on the subnet.
*/
        pub async fn get_subnet(
            &mut self,
            request: impl tonic::IntoRequest<super::GetSubnetRequest>,
        ) -> std::result::Result<tonic::Response<super::Subnet>, tonic::Status> {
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
                "/cbws.vpc.v1alpha1.VpcService/GetSubnet",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(GrpcMethod::new("cbws.vpc.v1alpha1.VpcService", "GetSubnet"));
            self.inner.unary(req, path, codec).await
        }
        /** Creates a subnet in a private network, with a prefix you choose.
 Requires `vpc.cbws.cloud/Subnet/create` on the private network. The new
 subnet, with its gateway, is in the operation's metadata.
*/
        pub async fn create_subnet(
            &mut self,
            request: impl tonic::IntoRequest<super::CreateSubnetRequest>,
        ) -> std::result::Result<
            tonic::Response<super::super::super::super::google::longrunning::Operation>,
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
                "/cbws.vpc.v1alpha1.VpcService/CreateSubnet",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(GrpcMethod::new("cbws.vpc.v1alpha1.VpcService", "CreateSubnet"));
            self.inner.unary(req, path, codec).await
        }
        /** Deletes a subnet and frees its prefix. Requires
 `vpc.cbws.cloud/Subnet/delete` on the subnet.
*/
        pub async fn delete_subnet(
            &mut self,
            request: impl tonic::IntoRequest<super::DeleteSubnetRequest>,
        ) -> std::result::Result<
            tonic::Response<super::super::super::super::google::longrunning::Operation>,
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
                "/cbws.vpc.v1alpha1.VpcService/DeleteSubnet",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(GrpcMethod::new("cbws.vpc.v1alpha1.VpcService", "DeleteSubnet"));
            self.inner.unary(req, path, codec).await
        }
        /** Lists ports, either the ports a project holds or the ports on a private
 network. See
 [ListPortsRequest.parent][cbws.vpc.v1alpha1.ListPortsRequest.parent].
*/
        pub async fn list_ports(
            &mut self,
            request: impl tonic::IntoRequest<super::ListPortsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListPortsResponse>,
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
                "/cbws.vpc.v1alpha1.VpcService/ListPorts",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(GrpcMethod::new("cbws.vpc.v1alpha1.VpcService", "ListPorts"));
            self.inner.unary(req, path, codec).await
        }
        /** Gets a port. Requires `vpc.cbws.cloud/Port/get` on the port, or on the
 private network it is attached to.
*/
        pub async fn get_port(
            &mut self,
            request: impl tonic::IntoRequest<super::GetPortRequest>,
        ) -> std::result::Result<tonic::Response<super::Port>, tonic::Status> {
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
                "/cbws.vpc.v1alpha1.VpcService/GetPort",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(GrpcMethod::new("cbws.vpc.v1alpha1.VpcService", "GetPort"));
            self.inner.unary(req, path, codec).await
        }
        /** Gets the IAM policy of a VPC or a private network. Requires
 `vpc.cbws.cloud/Vpc/getIAMPolicy` on the VPC, or
 `vpc.cbws.cloud/PrivateNetwork/getIAMPolicy` on the private network.

 The `resource` is the resource name of a VPC, such as
 `projects/my-project/vpcs/default`, or of a private network, such as
 `projects/my-project/vpcs/default/privateNetworks/nl-ein-1`. A binding on
 a VPC applies to every private network in it. A binding on a private
 network applies to that network only, so a network can be shared with
 other projects without sharing the rest of its VPC.
*/
        pub async fn get_policy(
            &mut self,
            request: impl tonic::IntoRequest<
                super::super::super::iam::policy::v1alpha1::GetPolicyRequest,
            >,
        ) -> std::result::Result<
            tonic::Response<super::super::super::iam::policy::v1alpha1::Policy>,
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
                "/cbws.vpc.v1alpha1.VpcService/GetPolicy",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(GrpcMethod::new("cbws.vpc.v1alpha1.VpcService", "GetPolicy"));
            self.inner.unary(req, path, codec).await
        }
        /** Replaces the IAM policy of a VPC or a private network. Requires
 `vpc.cbws.cloud/Vpc/setIAMPolicy` on the VPC, or
 `vpc.cbws.cloud/PrivateNetwork/setIAMPolicy` on the private network. The
 accepted resources are the same as for
 [GetPolicy][cbws.vpc.v1alpha1.VpcService.GetPolicy].
*/
        pub async fn set_policy(
            &mut self,
            request: impl tonic::IntoRequest<
                super::super::super::iam::policy::v1alpha1::SetPolicyRequest,
            >,
        ) -> std::result::Result<
            tonic::Response<super::super::super::iam::policy::v1alpha1::Policy>,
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
                "/cbws.vpc.v1alpha1.VpcService/SetPolicy",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(GrpcMethod::new("cbws.vpc.v1alpha1.VpcService", "SetPolicy"));
            self.inner.unary(req, path, codec).await
        }
        /** Returns which of the given permissions the caller has on a VPC or a
 private network. The accepted resources are the same as for
 [GetPolicy][cbws.vpc.v1alpha1.VpcService.GetPolicy].
*/
        pub async fn test_permissions(
            &mut self,
            request: impl tonic::IntoRequest<
                super::super::super::iam::policy::v1alpha1::TestPermissionsRequest,
            >,
        ) -> std::result::Result<
            tonic::Response<
                super::super::super::iam::policy::v1alpha1::TestPermissionsResponse,
            >,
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
                "/cbws.vpc.v1alpha1.VpcService/TestPermissions",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new("cbws.vpc.v1alpha1.VpcService", "TestPermissions"),
                );
            self.inner.unary(req, path, codec).await
        }
    }
}
/// Generated server implementations.
pub mod vpc_service_server {
    #![allow(
        unused_variables,
        dead_code,
        missing_docs,
        clippy::wildcard_imports,
        clippy::let_unit_value,
    )]
    use tonic::codegen::*;
    /// Generated trait containing gRPC methods that should be implemented for use with VpcServiceServer.
    #[async_trait]
    pub trait VpcService: std::marker::Send + std::marker::Sync + 'static {
        async fn list_vpcs(
            &self,
            request: tonic::Request<super::ListVpcsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListVpcsResponse>,
            tonic::Status,
        >;
        /** Gets a VPC. Requires `vpc.cbws.cloud/Vpc/get` on the VPC.
*/
        async fn get_vpc(
            &self,
            request: tonic::Request<super::GetVpcRequest>,
        ) -> std::result::Result<tonic::Response<super::Vpc>, tonic::Status>;
        /** Deletes a VPC. Requires `vpc.cbws.cloud/Vpc/delete` on the VPC.

 A VPC that still has private networks cannot be deleted: the call fails
 with FAILED_PRECONDITION and names them. Delete them first.
*/
        async fn delete_vpc(
            &self,
            request: tonic::Request<super::DeleteVpcRequest>,
        ) -> std::result::Result<
            tonic::Response<super::super::super::super::google::longrunning::Operation>,
            tonic::Status,
        >;
        /** Lists the private networks of a VPC. Requires
 `vpc.cbws.cloud/PrivateNetwork/list` on the VPC.
*/
        async fn list_private_networks(
            &self,
            request: tonic::Request<super::ListPrivateNetworksRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListPrivateNetworksResponse>,
            tonic::Status,
        >;
        /** Gets a private network. Requires `vpc.cbws.cloud/PrivateNetwork/get` on
 the private network.
*/
        async fn get_private_network(
            &self,
            request: tonic::Request<super::GetPrivateNetworkRequest>,
        ) -> std::result::Result<tonic::Response<super::PrivateNetwork>, tonic::Status>;
        /** Deletes a private network. Requires
 `vpc.cbws.cloud/PrivateNetwork/delete` on the private network.
*/
        async fn delete_private_network(
            &self,
            request: tonic::Request<super::DeletePrivateNetworkRequest>,
        ) -> std::result::Result<
            tonic::Response<super::super::super::super::google::longrunning::Operation>,
            tonic::Status,
        >;
        /** Lists the subnets of a private network. Requires
 `vpc.cbws.cloud/Subnet/list` on the private network.
*/
        async fn list_subnets(
            &self,
            request: tonic::Request<super::ListSubnetsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListSubnetsResponse>,
            tonic::Status,
        >;
        /** Gets a subnet. Requires `vpc.cbws.cloud/Subnet/get` on the subnet.
*/
        async fn get_subnet(
            &self,
            request: tonic::Request<super::GetSubnetRequest>,
        ) -> std::result::Result<tonic::Response<super::Subnet>, tonic::Status>;
        /** Creates a subnet in a private network, with a prefix you choose.
 Requires `vpc.cbws.cloud/Subnet/create` on the private network. The new
 subnet, with its gateway, is in the operation's metadata.
*/
        async fn create_subnet(
            &self,
            request: tonic::Request<super::CreateSubnetRequest>,
        ) -> std::result::Result<
            tonic::Response<super::super::super::super::google::longrunning::Operation>,
            tonic::Status,
        >;
        /** Deletes a subnet and frees its prefix. Requires
 `vpc.cbws.cloud/Subnet/delete` on the subnet.
*/
        async fn delete_subnet(
            &self,
            request: tonic::Request<super::DeleteSubnetRequest>,
        ) -> std::result::Result<
            tonic::Response<super::super::super::super::google::longrunning::Operation>,
            tonic::Status,
        >;
        /** Lists ports, either the ports a project holds or the ports on a private
 network. See
 [ListPortsRequest.parent][cbws.vpc.v1alpha1.ListPortsRequest.parent].
*/
        async fn list_ports(
            &self,
            request: tonic::Request<super::ListPortsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ListPortsResponse>,
            tonic::Status,
        >;
        /** Gets a port. Requires `vpc.cbws.cloud/Port/get` on the port, or on the
 private network it is attached to.
*/
        async fn get_port(
            &self,
            request: tonic::Request<super::GetPortRequest>,
        ) -> std::result::Result<tonic::Response<super::Port>, tonic::Status>;
        /** Gets the IAM policy of a VPC or a private network. Requires
 `vpc.cbws.cloud/Vpc/getIAMPolicy` on the VPC, or
 `vpc.cbws.cloud/PrivateNetwork/getIAMPolicy` on the private network.

 The `resource` is the resource name of a VPC, such as
 `projects/my-project/vpcs/default`, or of a private network, such as
 `projects/my-project/vpcs/default/privateNetworks/nl-ein-1`. A binding on
 a VPC applies to every private network in it. A binding on a private
 network applies to that network only, so a network can be shared with
 other projects without sharing the rest of its VPC.
*/
        async fn get_policy(
            &self,
            request: tonic::Request<
                super::super::super::iam::policy::v1alpha1::GetPolicyRequest,
            >,
        ) -> std::result::Result<
            tonic::Response<super::super::super::iam::policy::v1alpha1::Policy>,
            tonic::Status,
        >;
        /** Replaces the IAM policy of a VPC or a private network. Requires
 `vpc.cbws.cloud/Vpc/setIAMPolicy` on the VPC, or
 `vpc.cbws.cloud/PrivateNetwork/setIAMPolicy` on the private network. The
 accepted resources are the same as for
 [GetPolicy][cbws.vpc.v1alpha1.VpcService.GetPolicy].
*/
        async fn set_policy(
            &self,
            request: tonic::Request<
                super::super::super::iam::policy::v1alpha1::SetPolicyRequest,
            >,
        ) -> std::result::Result<
            tonic::Response<super::super::super::iam::policy::v1alpha1::Policy>,
            tonic::Status,
        >;
        /** Returns which of the given permissions the caller has on a VPC or a
 private network. The accepted resources are the same as for
 [GetPolicy][cbws.vpc.v1alpha1.VpcService.GetPolicy].
*/
        async fn test_permissions(
            &self,
            request: tonic::Request<
                super::super::super::iam::policy::v1alpha1::TestPermissionsRequest,
            >,
        ) -> std::result::Result<
            tonic::Response<
                super::super::super::iam::policy::v1alpha1::TestPermissionsResponse,
            >,
            tonic::Status,
        >;
    }
    /** Manages VPCs, the private networks and subnets inside them, and ports on
 those networks.

 Every call that changes something needs an `Idempotency-Key` request
 header that holds a UUID. Send the same key again to retry a call safely:
 the retry returns the operation of the first call instead of repeating the
 change. A call without the header fails with INVALID_ARGUMENT.

 Those calls return a `google.longrunning.Operation`. The work is done
 before the call returns, so the operation is always already done. The
 operation can be read again from the `google.longrunning.Operations`
 service on the same host.
*/
    #[derive(Debug)]
    pub struct VpcServiceServer<T> {
        inner: Arc<T>,
        accept_compression_encodings: EnabledCompressionEncodings,
        send_compression_encodings: EnabledCompressionEncodings,
        max_decoding_message_size: Option<usize>,
        max_encoding_message_size: Option<usize>,
    }
    impl<T> VpcServiceServer<T> {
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
    impl<T, B> tonic::codegen::Service<http::Request<B>> for VpcServiceServer<T>
    where
        T: VpcService,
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
                "/cbws.vpc.v1alpha1.VpcService/ListVpcs" => {
                    #[allow(non_camel_case_types)]
                    struct ListVpcsSvc<T: VpcService>(pub Arc<T>);
                    impl<
                        T: VpcService,
                    > tonic::server::UnaryService<super::ListVpcsRequest>
                    for ListVpcsSvc<T> {
                        type Response = super::ListVpcsResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ListVpcsRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as VpcService>::list_vpcs(&inner, request).await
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
                        let method = ListVpcsSvc(inner);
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
                "/cbws.vpc.v1alpha1.VpcService/GetVpc" => {
                    #[allow(non_camel_case_types)]
                    struct GetVpcSvc<T: VpcService>(pub Arc<T>);
                    impl<T: VpcService> tonic::server::UnaryService<super::GetVpcRequest>
                    for GetVpcSvc<T> {
                        type Response = super::Vpc;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetVpcRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as VpcService>::get_vpc(&inner, request).await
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
                        let method = GetVpcSvc(inner);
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
                "/cbws.vpc.v1alpha1.VpcService/DeleteVpc" => {
                    #[allow(non_camel_case_types)]
                    struct DeleteVpcSvc<T: VpcService>(pub Arc<T>);
                    impl<
                        T: VpcService,
                    > tonic::server::UnaryService<super::DeleteVpcRequest>
                    for DeleteVpcSvc<T> {
                        type Response = super::super::super::super::google::longrunning::Operation;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::DeleteVpcRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as VpcService>::delete_vpc(&inner, request).await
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
                        let method = DeleteVpcSvc(inner);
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
                "/cbws.vpc.v1alpha1.VpcService/ListPrivateNetworks" => {
                    #[allow(non_camel_case_types)]
                    struct ListPrivateNetworksSvc<T: VpcService>(pub Arc<T>);
                    impl<
                        T: VpcService,
                    > tonic::server::UnaryService<super::ListPrivateNetworksRequest>
                    for ListPrivateNetworksSvc<T> {
                        type Response = super::ListPrivateNetworksResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ListPrivateNetworksRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as VpcService>::list_private_networks(&inner, request)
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
                        let method = ListPrivateNetworksSvc(inner);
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
                "/cbws.vpc.v1alpha1.VpcService/GetPrivateNetwork" => {
                    #[allow(non_camel_case_types)]
                    struct GetPrivateNetworkSvc<T: VpcService>(pub Arc<T>);
                    impl<
                        T: VpcService,
                    > tonic::server::UnaryService<super::GetPrivateNetworkRequest>
                    for GetPrivateNetworkSvc<T> {
                        type Response = super::PrivateNetwork;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetPrivateNetworkRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as VpcService>::get_private_network(&inner, request)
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
                        let method = GetPrivateNetworkSvc(inner);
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
                "/cbws.vpc.v1alpha1.VpcService/DeletePrivateNetwork" => {
                    #[allow(non_camel_case_types)]
                    struct DeletePrivateNetworkSvc<T: VpcService>(pub Arc<T>);
                    impl<
                        T: VpcService,
                    > tonic::server::UnaryService<super::DeletePrivateNetworkRequest>
                    for DeletePrivateNetworkSvc<T> {
                        type Response = super::super::super::super::google::longrunning::Operation;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::DeletePrivateNetworkRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as VpcService>::delete_private_network(&inner, request)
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
                        let method = DeletePrivateNetworkSvc(inner);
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
                "/cbws.vpc.v1alpha1.VpcService/ListSubnets" => {
                    #[allow(non_camel_case_types)]
                    struct ListSubnetsSvc<T: VpcService>(pub Arc<T>);
                    impl<
                        T: VpcService,
                    > tonic::server::UnaryService<super::ListSubnetsRequest>
                    for ListSubnetsSvc<T> {
                        type Response = super::ListSubnetsResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ListSubnetsRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as VpcService>::list_subnets(&inner, request).await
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
                        let method = ListSubnetsSvc(inner);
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
                "/cbws.vpc.v1alpha1.VpcService/GetSubnet" => {
                    #[allow(non_camel_case_types)]
                    struct GetSubnetSvc<T: VpcService>(pub Arc<T>);
                    impl<
                        T: VpcService,
                    > tonic::server::UnaryService<super::GetSubnetRequest>
                    for GetSubnetSvc<T> {
                        type Response = super::Subnet;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetSubnetRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as VpcService>::get_subnet(&inner, request).await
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
                        let method = GetSubnetSvc(inner);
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
                "/cbws.vpc.v1alpha1.VpcService/CreateSubnet" => {
                    #[allow(non_camel_case_types)]
                    struct CreateSubnetSvc<T: VpcService>(pub Arc<T>);
                    impl<
                        T: VpcService,
                    > tonic::server::UnaryService<super::CreateSubnetRequest>
                    for CreateSubnetSvc<T> {
                        type Response = super::super::super::super::google::longrunning::Operation;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CreateSubnetRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as VpcService>::create_subnet(&inner, request).await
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
                        let method = CreateSubnetSvc(inner);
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
                "/cbws.vpc.v1alpha1.VpcService/DeleteSubnet" => {
                    #[allow(non_camel_case_types)]
                    struct DeleteSubnetSvc<T: VpcService>(pub Arc<T>);
                    impl<
                        T: VpcService,
                    > tonic::server::UnaryService<super::DeleteSubnetRequest>
                    for DeleteSubnetSvc<T> {
                        type Response = super::super::super::super::google::longrunning::Operation;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::DeleteSubnetRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as VpcService>::delete_subnet(&inner, request).await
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
                        let method = DeleteSubnetSvc(inner);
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
                "/cbws.vpc.v1alpha1.VpcService/ListPorts" => {
                    #[allow(non_camel_case_types)]
                    struct ListPortsSvc<T: VpcService>(pub Arc<T>);
                    impl<
                        T: VpcService,
                    > tonic::server::UnaryService<super::ListPortsRequest>
                    for ListPortsSvc<T> {
                        type Response = super::ListPortsResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ListPortsRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as VpcService>::list_ports(&inner, request).await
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
                        let method = ListPortsSvc(inner);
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
                "/cbws.vpc.v1alpha1.VpcService/GetPort" => {
                    #[allow(non_camel_case_types)]
                    struct GetPortSvc<T: VpcService>(pub Arc<T>);
                    impl<
                        T: VpcService,
                    > tonic::server::UnaryService<super::GetPortRequest>
                    for GetPortSvc<T> {
                        type Response = super::Port;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetPortRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as VpcService>::get_port(&inner, request).await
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
                        let method = GetPortSvc(inner);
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
                "/cbws.vpc.v1alpha1.VpcService/GetPolicy" => {
                    #[allow(non_camel_case_types)]
                    struct GetPolicySvc<T: VpcService>(pub Arc<T>);
                    impl<
                        T: VpcService,
                    > tonic::server::UnaryService<
                        super::super::super::iam::policy::v1alpha1::GetPolicyRequest,
                    > for GetPolicySvc<T> {
                        type Response = super::super::super::iam::policy::v1alpha1::Policy;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::super::super::iam::policy::v1alpha1::GetPolicyRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as VpcService>::get_policy(&inner, request).await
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
                        let method = GetPolicySvc(inner);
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
                "/cbws.vpc.v1alpha1.VpcService/SetPolicy" => {
                    #[allow(non_camel_case_types)]
                    struct SetPolicySvc<T: VpcService>(pub Arc<T>);
                    impl<
                        T: VpcService,
                    > tonic::server::UnaryService<
                        super::super::super::iam::policy::v1alpha1::SetPolicyRequest,
                    > for SetPolicySvc<T> {
                        type Response = super::super::super::iam::policy::v1alpha1::Policy;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::super::super::iam::policy::v1alpha1::SetPolicyRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as VpcService>::set_policy(&inner, request).await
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
                        let method = SetPolicySvc(inner);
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
                "/cbws.vpc.v1alpha1.VpcService/TestPermissions" => {
                    #[allow(non_camel_case_types)]
                    struct TestPermissionsSvc<T: VpcService>(pub Arc<T>);
                    impl<
                        T: VpcService,
                    > tonic::server::UnaryService<
                        super::super::super::iam::policy::v1alpha1::TestPermissionsRequest,
                    > for TestPermissionsSvc<T> {
                        type Response = super::super::super::iam::policy::v1alpha1::TestPermissionsResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::super::super::iam::policy::v1alpha1::TestPermissionsRequest,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as VpcService>::test_permissions(&inner, request).await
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
                        let method = TestPermissionsSvc(inner);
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
    impl<T> Clone for VpcServiceServer<T> {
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
    pub const SERVICE_NAME: &str = "cbws.vpc.v1alpha1.VpcService";
    impl<T> tonic::server::NamedService for VpcServiceServer<T> {
        const NAME: &'static str = SERVICE_NAME;
    }
}
