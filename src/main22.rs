use opencv::core::Vector;
use opencv::{core, highgui, imgproc, objdetect, prelude::*,  videoio};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut camera =
        videoio::VideoCapture::new(0, videoio::CAP_ANY).map_err(|e| format!("Failed to lock effect state: {}", e))?;

    let xml = "/opt/homebrew/Cellar/opencv/4.12.0/share/opencv4/haarcascades/haarcascade_frontalface_default.xml";
    let mut face_detector = objdetect::CascadeClassifier::new(xml).map_err(|e| format!("Failed to load cascade: {}", e))?;
    let mut img = Mat::default();
    loop {
        camera.read(&mut img)?;
        let mut gray = Mat::default();
        imgproc::cvt_color_def(&img, &mut gray, imgproc::COLOR_BGR2GRAY)?;
        let mut faces = Vector::<core::Rect>::new();
        face_detector.detect_multi_scale(
            &gray,
            &mut faces,
            1.1,
            10,
            objdetect::CASCADE_SCALE_IMAGE,
            core::Size::new(10, 10),
            core::Size::new(0, 0),
        )?;

        println!("{:?}", faces);
        if faces.len() > 0 {
            for face in faces.iter() {
                imgproc::rectangle(
                    &mut img,
                    face,
                    core::Scalar::new(0f64, 255f64, 0f64, 0f64),
                    2,
                    imgproc::LINE_8,
                    0,
                )?;
            }
        }
        highgui::imshow("gray", &img).map_err(|e| format!("Failed to show image"))?;
        highgui::wait_key(1).map_err(|e| format!("Failed to show image"))?;
    }
}
