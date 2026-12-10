//! Stand-ins for `ImageStore.swift`: `ImageStore`, `Image`, `InitImage` and
//! `KernelImage`.

use super::CzAuthentication;
use super::CzLocalContentStore;
use super::CzResult;
use super::CzTask;
use crate::containerization::image;
use crate::containerization::vm;
use crate::containerization_oci;
use crate::platform;
use crate::task::Completion;
use std::convert::Infallible;

taken!(
  image_store -> CzImageStore,
  image -> CzImage,
  images -> CzImages,
  init_image -> CzInitImage,
  kernel_image -> CzKernelImage,
  kernel -> vm::Kernel,
);

handles!(CzImageStore, CzImages, CzImage, CzInitImage, CzKernelImage);

failing!(cz_image_store_new(&str), cz_image_store_default());

// `ImageStore(path:contentStore:)` and `Image(description:contentStore:)`.
uninhabited!(CzLocalContentStore {
  fn image_store(&str) -> CzResult;
  fn image(image::Description) -> CzImage;
});

uninhabited!(CzImageStore {
  fn path() -> String;
  fn create_init_image(
    &str,
    &str,
    containerization_oci::image::Platform,
    Vec<String>,
    Vec<String>,
    CzLocalContentStore,
    Completion,
  ) -> CzTask;
  fn create_kernel_image(
    &str,
    Vec<vm::Kernel>,
    Vec<String>,
    Vec<String>,
    CzLocalContentStore,
    Completion,
  ) -> CzTask;
  fn get(&str, bool, Completion) -> CzTask;
  fn get_or_nil(&str, Completion) -> CzTask;
  fn list(Completion) -> CzTask;
  fn delete(&str, bool, Completion) -> CzTask;
  fn tag(&str, &str, Completion) -> CzTask;
  fn pull(
    &str,
    bool,
    containerization_oci::image::Platform,
    bool,
    CzAuthentication,
    platform::Progress,
    usize,
    Completion,
  ) -> CzTask;
  fn platforms(&str, bool, CzAuthentication, Completion) -> CzTask;
  fn push(
    &str,
    bool,
    containerization_oci::image::Platform,
    bool,
    CzAuthentication,
    platform::Progress,
    Completion,
  ) -> CzTask;
  fn push_references(
    Vec<String>,
    bool,
    containerization_oci::image::Platform,
    bool,
    CzAuthentication,
    usize,
    platform::Progress,
    Completion,
  ) -> CzTask;
  fn get_init_image(&str, CzAuthentication, platform::Progress, Completion) -> CzTask;
  fn save(Vec<String>, &str, bool, containerization_oci::image::Platform, Completion) -> CzTask;
  fn clean_up_orphaned_blobs(Completion) -> CzTask;
  fn calculate_orphaned_blobs_size(Completion) -> CzTask;
  fn create(image::Description, Completion) -> CzTask;
  fn load(&str, platform::Progress, Completion) -> CzTask;
  fn load_as(&str, &str, bool, containerization_oci::image::Platform, platform::Progress, Completion) -> CzTask;
});

uninhabited!(CzImages {
  fn len() -> usize;
  fn at(usize) -> CzImage;
});

uninhabited!(CzImage {
  fn duplicate() -> CzImage;
  fn init_image() -> CzInitImage;
  fn kernel_image() -> CzKernelImage;
  fn reference() -> String;
  fn digest() -> String;
  fn media_type() -> String;
  fn descriptor() -> CzResult;
  fn index(Completion) -> CzTask;
  fn manifest(containerization_oci::image::Platform, Completion) -> CzTask;
  fn descriptor_for(containerization_oci::image::Platform, Completion) -> CzTask;
  fn config(containerization_oci::image::Platform, Completion) -> CzTask;
  fn referenced_digests(Completion) -> CzTask;
  fn get_content(&str, Completion) -> CzTask;
});

uninhabited!(CzKernelImage {
  fn duplicate() -> CzKernelImage;
  fn name() -> String;
  fn kernel(vm::SystemPlatform, Completion) -> CzTask;
});

uninhabited!(CzInitImage {
  fn duplicate() -> CzInitImage;
  fn name() -> String;
  fn init_block(&str, vm::SystemPlatform, Completion) -> CzTask;
});
