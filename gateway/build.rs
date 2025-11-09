// Build script for compiling Protocol Buffers

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Compile .proto files into Rust code
    tonic_build::configure()
        .build_server(false)  // Gateway is client only, not server
        .build_client(true)   // Generate client code
        .compile(
            &["../proto/rag_service.proto"],  // Proto files to compile
            &["../proto"],                     // Include directories
        )?;

    // Re-run build script if proto file changes
    println!("cargo:rerun-if-changed=../proto/rag_service.proto");

    Ok(())
}
