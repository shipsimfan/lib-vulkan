use crate::{VkDeviceSize, VkExtent3D, VkImageSubresourceLayers, VkOffset3D};

// rustdoc imports
#[allow(unused_imports)]
use crate::VK_VERSION_1_0;

/// Structure specifying a buffer image copy operation
///
/// Provided by [`VK_VERSION_1_0`]
#[repr(C)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VkBufferImageCopy {
    /// `buffer_offset` is the offset in bytes from the start of the buffer object where the image
    /// data is copied from or to.
    pub buffer_offset: VkDeviceSize,

    /// `buffer_row_length` specifies in texels a subregion of a larger two- or three-dimensional
    /// image in buffer memory, and control the addressing calculations. If this value is zero,
    /// that aspect of the buffer memory is considered to be tightly packed according to the
    /// `image_extent`.
    ///
    /// # Valid Usage
    ///  - `buffer_row_length` must be 0, or greater than or equal to the width member of
    ///    `image_extent`
    pub buffer_row_length: u32,

    /// `buffer_image_height` specifies in texels a subregion of a larger two- or three-dimensional
    /// image in buffer memory, and control the addressing calculations. If this value is zero,
    /// that aspect of the buffer memory is considered to be tightly packed according to the
    /// `image_extent`.
    ///
    /// # Valid Usage
    ///  - `buffer_image_height` must be 0, or greater than or equal to the height member of
    ///    `image_extent`
    pub buffer_image_height: u32,

    /// `image_subresource` is a [`VkImageSubresourceLayers`] used to specify the specific image
    /// subresources of the image used for the source or destination image data.
    ///
    /// # Valid Usage
    ///  - The `aspect_mask` member of `image_subresource` must only have a single bit set
    ///
    /// # Valid Usage (Implicit)
    ///  - `image_subresource` must be a valid [`VkImageSubresourceLayers`] structure
    pub image_subresource: VkImageSubresourceLayers,

    /// `image_offset` selects the initial x, y, z offsets in texels of the sub-region of the
    /// source or destination image data.
    pub image_offset: VkOffset3D,

    /// `image_extent` is the size in texels of the image to copy in width, height and depth.
    ///
    /// # Valid Usage
    ///  - `image_extent.width` must not be 0
    ///  - `image_extent.height` must not be 0
    ///  - `image_extent.depth` must not be 0
    pub image_extent: VkExtent3D,
}

const impl Default for VkBufferImageCopy {
    fn default() -> Self {
        VkBufferImageCopy {
            buffer_offset: 0,
            buffer_row_length: 0,
            buffer_image_height: 0,
            image_subresource: VkImageSubresourceLayers::default(),
            image_offset: VkOffset3D::default(),
            image_extent: VkExtent3D::default(),
        }
    }
}
