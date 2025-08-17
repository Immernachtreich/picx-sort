use std::{ error::Error, ffi::OsStr, fs, io::Cursor, path::{ Path, PathBuf } };
use base64::{ engine::general_purpose, Engine };
use image::{ DynamicImage, ImageFormat, ImageReader };
use reqwest::Client;
use serde::{ Deserialize, Serialize };

const IMAGES_DIRECTORY: &str = "./images";
const OUTPUT_DIRECTORY: &str = "./sorted";
const OLLAMA_API_ENDPOINT: &str = "http://localhost:11434/api/generate";
const IMAGE_FILE_TYPES: [&str; 6] = ["png", "jpg", "jpeg", "gif", "bmp", "webp"];
const OLLAMA_MODEL: &str = "llava";

#[derive(Serialize)]
struct OllamaRequest<'a> {
    model: &'a str,
    prompt: &'a str,
    images: Vec<String>,
    stream: bool,
}

#[derive(Deserialize)]
struct OllamaResponse {
    response: String,
}

/// Checks if a file is an image by checking if its extension is in the `IMAGE_FILE_TYPES` list.
///
/// # Arguments
///
/// * `entry` - The `fs::DirEntry` representing the file to check.
fn is_image(entry: &fs::DirEntry) -> bool {
    entry
        .path() // get the path
        .extension() // get the extension from the path
        .and_then(OsStr::to_str) // convert extention to str
        .map(|s| s.to_lowercase()) // convert str to lowercase
        .map_or(false, |ext| IMAGE_FILE_TYPES.contains(&ext.as_str())) // check if the extension is in the image file type list
}

/// Opens an image file, decodes it into an RGB buffer, and encodes it as a standard JPEG image.
///
/// # Arguments
///
/// * `path` - The path to the image file to be read.
///
/// # Returns
///
/// A `Result` type containing a `String` representing the base64-encoded JPEG image, or an error message.
fn normalize_and_encode_to_base64(path: &Path) -> Result<String, Box<dyn std::error::Error>> {
    // Open and decode image to a standard RGB buffer
    let img = ImageReader::open(path)?.with_guessed_format()?.decode()?;
    let rgb_img = img.to_rgb8(); // forces RGB color space

    // Re-encode as standard JPEG
    let mut buf: Vec<u8> = Vec::new();

    DynamicImage::ImageRgb8(rgb_img).write_to(&mut Cursor::new(&mut buf), ImageFormat::Jpeg)?;

    Ok(general_purpose::STANDARD.encode(&buf))
}

/// Asynchronously sends a request to the Ollama API to label an image.
///
/// # Arguments
///
/// * `request_client` - A reference to a `reqwest::Client` used to send the request.
/// * `image_path` - The path to the image file to be labeled.
///
/// # Returns
///
/// A `Result` containing the lowercase label of the image, or an error if the request fails.
async fn get_image_label(
    request_client: &Client,
    image_path: &Path
) -> Result<String, Box<dyn Error>> {
    let encoded_image: String = normalize_and_encode_to_base64(&image_path)?;

    let request_body: OllamaRequest = OllamaRequest {
        model: OLLAMA_MODEL,
        prompt: "Label this image with one single tag. Respond with only one or two words",
        images: vec![encoded_image],
        stream: false,
    };

    let response = request_client
        .post(OLLAMA_API_ENDPOINT)
        .json(&request_body)
        .send().await?
        .json::<OllamaResponse>().await?;

    Ok(response.response.trim().to_lowercase().to_string())
}

/// Moves an image file to a directory named after the provided label.
///
/// Creates the output directory if it doesn't exist.
///
/// # Arguments
///
/// * `image_path` - The path to the image file to be moved.
/// * `label` - The label to be used for the output directory name.
///
/// # Returns
///
/// An empty `Result` type.
fn move_image_to_folder(image_path: &Path, label: &str) -> Result<(), Box<dyn Error>> {
    let output_dir: PathBuf = Path::new(OUTPUT_DIRECTORY).join(label);

    fs::create_dir_all(&output_dir)?;

    let filename: &OsStr = image_path.file_name().unwrap();
    let target_path: PathBuf = output_dir.join(filename);

    fs::rename(&image_path, &target_path)?;

    println!("📸 {} --> 📂 {}", filename.display(), label);

    Ok(())
}

#[tokio::main]
async fn main() -> () {
    let images_directory: &Path = Path::new(IMAGES_DIRECTORY);
    let request_client: Client = Client::new();

    let images_dir = fs
        ::read_dir(images_directory)
        .expect("❌ Failed to read directory")
        .filter_map(Result::ok)
        .filter(is_image);

    for image in images_dir {
        match get_image_label(&request_client, &image.path()).await {
            Ok(label) => {
                if let Err(e) = move_image_to_folder(&image.path(), &label) {
                    eprintln!("❌ Failed to move {:?}: {}", image.file_name().display(), e);
                };
            }
            Err(e) => {
                eprintln!("❌ Failed to classify {:?}: {}", &image.file_name(), e);
            }
        }
    }
}
