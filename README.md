# Image Sorting

This project is a simple tool that sorts images into folders based on their contents. It uses the Ollama API to label the images and then moves them into a folder named after the label.

## Usage

1. Clone the repository.
2. Install the dependencies by running `cargo build`.
3. Place the images you want to sort in the `images` directory.
4. Run the program by executing `cargo run`.
5. The sorted images will be placed in the `sorted` directory.

## Configuration

The program can be configured by modifying the following constants in the `src/main.rs` file:

- `IMAGES_DIRECTORY`: The directory where the images are stored.
- `OUTPUT_DIRECTORY`: The directory where the sorted images will be placed.
- `OLLAMA_API_ENDPOINT`: The URL of the Ollama API.
- `IMAGE_FILE_TYPES`: The file types that are considered images.
- `OLLAMA_MODEL`: The model to use for labeling the images.

## Requirements

- Rust 1.54.0 or higher.
- A local ollama instance to be running. If using a cloud provider replace the `OLLAMA_API_ENDPOINT` with the desired URL.

## License

This project is licensed under the MIT License. See the [LICENSE](LICENSE.md) file for more information.
