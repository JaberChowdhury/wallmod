#[tokio::main]
async fn main() {
    let img = image::RgbaImage::new(100, 100);
    let shader = wallmod::backend::shaders::get_shader("CRT Scanlines").unwrap();
    let res = wallmod::backend::shader_pipeline::run_compute_shader(&img, shader).await;
    println!("Success: {:?}", res.is_some());
}
