use crate::{VkBuffer, VkBufferImageCopy, VkCommandBuffer, VkImage, VkImageLayout};
use std::ffi::CStr;

// rustdoc imports
#[allow(unused_imports)]
use crate::{
    VK_REMAINING_ARRAY_LAYERS, VK_VERSION_1_0, VkBufferUsageFlag, VkCommandPool, VkDevice,
    VkDeviceMemory, VkFormat, VkImageAspectFlag, VkImageCreateFlag, VkImageCreateInfo, VkImageType,
    VkImageUsageFlag, VkQueueFamilyProperties, VkQueueFlag, VkSampleCountFlag,
    khr_surface::VkSurfaceTransformFlagKhr,
};

/// Copy data from a buffer into an image
///
/// # Parameters
///  - `command_buffer` is the command buffer into which the command will be recorded.
///  - `src_buffer` is the source buffer.
///  - `dst_image` is the destination image.
///  - `dst_image_layout` is the layout of the destination image subresources for the copy.
///  - `region_count` is the number of regions to copy.
///  - `regions` is a pointer to an array of [`VkBufferImageCopy`] structures specifying the
///    regions to copy.
///
/// # Description
/// Each source region specified by `regions` is copied from the source buffer to the destination
/// region of the destination image according to the addressing calculations for each resource. If
/// any region accesses a depth aspect in `dst_image` and the [`ext_depth_range_unrestricted`]
/// extension is not enabled, values copied from `src_buffer` outside of the range `[0, 1]` will be
/// written as poison to the destination image.
///
/// Copy regions for the image must be aligned to a multiple of the texel block extent in each
/// dimension, except at the edges of the image, where region extents must match the edge of the
/// image.
///
/// # Valid Usage
///  - If `dst_image` is non-sparse then the image or each specified disjoint plane must be bound
///    completely and contiguously to a single [`VkDeviceMemory`] object
///  - The `image_subresource.mip_level` member of each element of `regions` must be less than the
///    `mip_levels` specified in [`VkImageCreateInfo`] when `dst_image` was created
///  - If `image_subresource.layer_count` is not [`VK_REMAINING_ARRAY_LAYERS`],
///    `image_subresource.base_array_layer + image_subresource.layer_count` of each element of
///    `regions` must be less than or equal to the `array_layers` specified in
///    [`VkImageCreateInfo`] when `dst_image` was created
///  - `dst_image` must not have been created with flags containing
///    [`VkImageCreateFlag::SubsampledExt`]
///  - For each element of `regions`, `image_offset.x` and (`image_extent.width + image_offset.x`)
///    must both be greater than or equal to 0 and less than or equal to the width of the specified
///    `image_subresource` of `dst_image`
///  - For each element of `regions`, `image_offset.y` and (`image_extent.height + image_offset.y`)
///    must both be greater than or equal to 0 and less than or equal to the height of the
///    specified `image_subresource` of `dst_image`
///  - `dst_image` must have a sample count equal to [`VkSampleCountFlag::_1`]
///  - If `command_buffer` is an unprotected command buffer and `protected_no_fault` is not
///    supported, `src_buffer` must not be a protected buffer
///  - If `command_buffer` is an unprotected command buffer and `protected_no_fault` is not
///    supported, `dst_image` must not be a protected image
///  - If `command_buffer` is a protected command buffer and `protected_no_fault` is not supported,
///    `dst_image` must not be an unprotected image
///  - If the `maintenance11` feature is not enabled, and the queue family used to create the
///    [`VkCommandPool`] which `command_buffer` was allocated from does not support
///    [`VkQueueFlag::Graphics`] or [`VkQueueFlag::Compute`], the `buffer_offset` member of any
///    element of `regions` must be a multiple of 4
///  - The `image_offset` and `image_extent` members of each element of `regions` must respect the
///    image transfer granularity requirements of `command_buffer`’s command pool’s queue family,
///    as described in [`VkQueueFamilyProperties`]
///  - If the queue family used to create the [`VkCommandPool`] which `command_buffer` was
///    allocated from does not support [`VkQueueFlag::Graphics`], and the `maintenance10` feature
///    is not enabled, for each element of `regions`, the `aspect_mask` member of
///    `image_subresource` must not be [`VkImageAspectFlag::Depth`] or
///    [`VkImageAspectFlag::Stencil`]
///  - If the queue family used to create the [`VkCommandPool`] which `command_buffer` was
///    allocated from does not support [`VkQueueFlag::Graphics`] but does support
///    [`VkQueueFlag::Compute`], and in any element of `regions` the `aspect_mask` member of
///    `image_subresource` is [`VkImageAspectFlag::Depth`], then the format features of `dst_image`
///    must contain [`VkFormatFeatureFlag2::DepthCopyOnComputeQueueKhr`]
///  - If the queue family used to create the [`VkCommandPool`] which `command_buffer` was
///    allocated from does not support [`VkQueueFlag::Graphics`] and [`VkQueueFlag::Compute`], but
///    does support [`VkQueueFlag::Transfer`], and in any element of `regions` the `aspect_mask`
///    member of `image_subresource` is [`VkImageAspectFlag::Depth`], then the format features of
///    `dst_image` must contain [`VkFormatFeatureFlag2::DepthCopyOnTransferQueueKhr`]
///  - If the queue family used to create the [`VkCommandPool`] which `command_buffer` was
///    allocated from does not support [`VkQueueFlag::Graphics`] but does support
///    [`VkQueueFlag::Compute`], and in any element of `regions` the `aspect_mask` member of
///    `image_subresource` is [`VkImageAspectFlag::Stencil`], then the format features of
///    `dst_image` must contain [`VkFormatFeatureFlag2::StencilCopyOnComputeQueueKhr`]
///  - If the queue family used to create the [`VkCommandPool`] which `command_buffer` was
///    allocated from does not support [`VkQueueFlag::Graphics`] and [`VkQueueFlag::Compute`], but
///    does support [`VkQueueFlag::Transfer`], and in any element of `regions` the `aspect_mask`
///    member of `image_subresource` is [`VkImageAspectFlag::Stencil`], then the format features of
///    `dst_image` must contain [`VkFormatFeatureFlag2::StencilCopyOnTransferQueueKhr`]
///  - `src_buffer` must be large enough to contain all buffer locations that are accessed
///    according to Buffer and Image Addressing, for each element of `regions`
///  - Each memory location accessed by this command must not be accessed by both a source region
///    and a destination region, as specified in `regions` and accessed according to Buffer and
///    Image Addressing
///  - Each memory location accessed by this command must not be accessed by more than one
///    destination region, as specified by `regions` and accessed according to Buffer and Image
///    Addressing
///  - `src_buffer` must have been created with the [`VkBufferUsageFlag::TransferSrc`] usage flag
///    set
///  - The format features of `dst_image` must contain [`VkFormatFeatureFlag::TransferDst`]
///  - If `src_buffer` is non-sparse then it must be bound completely and contiguously to a single
///    [`VkDeviceMemory`] object
///  - `dst_image` must have been created with the [`VkImageUsageFlag::TransferDst`] usage flag set
///  - `dst_image_layout` must specify the layout of the image subresources of `dst_image`
///    specified in `regions` at the time this command is executed on a [`VkDevice`]
///  - `dst_image_layout` must be [`VkImageLayout::SharedPresentKhr`],
///    [`VkImageLayout::TransferDstOptimal`], or [`VkImageLayout::General`]
///  - If [`ext_depth_range_unrestricted`] is not enabled, for each element of `regions` whose
///    `image_subresource` contains a depth aspect, the data in `src_buffer` must be in the range
///    `[0, 1]`
///  - If `dst_image` is of type [`VkImageType::_1d`], then for each element of `regions`,
///    `image_offset.y` must be 0 and `image_extent.height` must be 1
///  - For each element of `regions`, `image_offset.z` and (`image_extent.depth + image_offset.z`)
///    must both be greater than or equal to 0 and less than or equal to the depth of the specified
///    `image_subresource` of `dst_image`
///  - If `dst_image` is of type [`VkImageType::_1d`] or [`VkImageType::_2d`], then for each
///    element of `regions`, `image_offset.z` must be 0 and `image_extent.depth` must be 1
///  - For each element of `regions`, if [`VkCopyCommandTransformInfoQcom::transform`] is equal to
///    [`VkSurfaceTransformFlagKhr::IdentityKhr`] or [`VkSurfaceTransformFlagKhr::Rotate270Khr`],
///    `image_offset.x` must be a multiple of the texel block extent width of the [`VkFormat`] of
///    `dst_image`
///  - For each element of `regions`, if [`VkCopyCommandTransformInfoQcom::transform`] is equal to
///    [`VkSurfaceTransformFlagKhr::Rotate180Khr`] or [`VkSurfaceTransformFlagKhr::Rotate90Khr`],
///    and `image_offset.x` does not equal the width of the subresource specified by
///    `image_subresource`, `image_offset.x` must be a multiple of the texel block extent width of
///    the [`VkFormat`] of `dst_image`
///  - For each element of `regions`, if [`VkCopyCommandTransformInfoQcom::transform`] is equal to
///    [`VkSurfaceTransformFlagKhr::IdentityKhr`] or [`VkSurfaceTransformFlagKhr::Rotate90Khr`],
///    `image_offset.y` must be a multiple of the texel block extent height of the [`VkFormat`] of
///    `dst_image`
///  - For each element of `regions`, if [`VkCopyCommandTransformInfoQcom::transform`] is equal to
///    [`VkSurfaceTransformFlagKhr::Rotate270Khr`] or [`VkSurfaceTransformFlagKhr::Rotate180Khr`],
///    and `image_offset.y` does not equal the height of the subresource specified by
///    `image_subresource`, `image_offset.y` must be a multiple of the texel block extent height of
///    the [`VkFormat`] of `dst_image`
///  - For each element of `regions`, `image_offset.z` must be a multiple of the texel block extent
///    depth of the [`VkFormat`] of `dst_image`
///  - For each element of `regions`, if [`VkCopyCommandTransformInfoQcom::transform`] is equal to
///    [`VkSurfaceTransformFlagKhr::IdentityKhr`], and the sum of `image_offset.x` and
///    `extent.width` does not equal the width of the subresource specified by `image_subresource`,
///    `extent.width` must be a multiple of the texel block extent width of the [`VkFormat`] of
///    `dst_image`
///  - For each element of `regions`, if [`VkCopyCommandTransformInfoQcom::transform`] is equal to
///    [`VkSurfaceTransformFlagKhr::Rotate90Khr`], the difference of `image_offset.x` and
///    `extent.height` must be a multiple of the texel block extent width of the [`VkFormat`] of
///    `dst_image`
///  - For each element of `regions`, if [`VkCopyCommandTransformInfoQcom::transform`] is equal to
///    [`VkSurfaceTransformFlagKhr::Rotate180Khr`], the difference of `image_offset.x` and
///    `extent.width` must be a multiple of the texel block extent width of the [`VkFormat`] of
///    `dst_image`
///  - For each element of `regions`, if [`VkCopyCommandTransformInfoQcom::transform`] is equal to
///    [`VkSurfaceTransformFlagKhr::Rotate270Khr`], the sum of `image_offset.x` and `extent.height`
///    does not equal the width of the subresource specified by `image_subresource`,
///    `extent.height` must be a multiple of the texel block extent width of the [`VkFormat`] of
///    `dst_image`
///  - For each element of `regions`, if [`VkCopyCommandTransformInfoQcom::transform`] is equal to
///    [`VkSurfaceTransformFlagKhr::IdentityKhr`], and the sum of `image_offset.y` and
///    `extent.height` does not equal the height of the subresource specified by
///    `image_subresource`, `extent.height` must be a multiple of the texel block extent height of
///    the [`VkFormat`] of `dst_image`
///  - For each element of `regions`, if [`VkCopyCommandTransformInfoQcom::transform`] is equal to
///    [`VkSurfaceTransformFlagKhr::Rotate90Khr`], the sum of `image_offset.y` and `extent.width`
///    does not equal the height of the subresource specified by `image_subresource`,
///    `extent.width` must be a multiple of the texel block extent height of the [`VkFormat`] of
///    `dst_image`
///  - For each element of `regions`, if [`VkCopyCommandTransformInfoQcom::transform`] is equal to
///    [`VkSurfaceTransformFlagKhr::Rotate180Khr`], the difference of `image_offset.y` and
///    `extent.height` must be a multiple of the texel block extent height of the [`VkFormat`] of
///    `dst_image`
///  - For each element of `regions`, if [`VkCopyCommandTransformInfoQcom::transform`] is equal to
///    [`VkSurfaceTransformFlagKhr::Rotate270Khr`], the difference of `image_offset.y` and
///    `extent.width` must be a multiple of the texel block extent height of the [`VkFormat`] of
///    `dst_image`
///  - For each element of `regions`, if the sum of `image_offset.z` and `extent.depth` does not
///    equal the depth of the subresource specified by `src_subresource`, `extent.depth` must be a
///    multiple of the texel block extent depth of the [`VkFormat`] of `dst_image`
///  - For each element of `regions`, `image_subresource.aspect_mask` must specify aspects present
///    in `dst_image`
///  - If `dst_image` has a multi-planar format, then for each element of `regions`,
///    `image_subresource.aspect_mask` must be a single valid multi-planar aspect mask bit
///  - If `dst_image` is of type [`VkImageType::_3d`], for each element of `regions`,
///    `image_subresource.base_array_layer` must be 0 and `image_subresource.layer_count` must be 1
///  - For each element of `regions`, `buffer_row_length` must be a multiple of the texel block
///    extent width of the [`VkFormat`] of `dst_image`
///  - For each element of `regions`, `buffer_image_height` must be a multiple of the texel block
///    extent height of the [`VkFormat`] of `dst_image`
///  - For each element of `regions`, `buffer_row_length` divided by the texel block extent width
///    and then multiplied by the texel block size of `dst_image` must be less than or equal to
///    `2^31 - 1`
///  - If `dst_image` does not have either a depth/stencil format or a multi-planar format, then
///    for each element of `regions`, `buffer_offset` must be a multiple of the texel block size
///  - If `dst_image` has a multi-planar format, then for each element of `regions`,
///    `buffer_offset` must be a multiple of the element size of the compatible format for the
///    format and the `aspect_mask` of the `image_subresource` as defined in Compatible Formats of
///    Planes of Multi-Planar Formats
///  - If `dst_image` has a depth/stencil format, the `buffer_offset` member of any element of
///    `regions` must be a multiple of 4
///
/// # Valid Usage (Implicit)
///  - `command_buffer` must be a valid [`VkCommandBuffer`] handle
///  - `src_buffer` must be a valid [`VkBuffer`] handle
///  - `dst_image` must be a valid [`VkImage`] handle
///  - `dst_image_layout` must be a valid [`VkImageLayout`] value
///  - `regions` must be a valid pointer to an array of `region_count` valid [`VkBufferImageCopy`]
///    structures
///  - `command_buffer` must be in the recording state
///  - The [`VkCommandPool`] that `command_buffer` was allocated from must support
///    [`VkQueueFlag::Compute`], [`VkQueueFlag::Graphics`], or [`VkQueueFlag::Transfer`] operations
///  - This command must only be called outside of a render pass instance
///  - This command must not be called between suspended render pass instances
///  - This command must only be called outside of a video coding scope
///  - `region_count` must be greater than 0
///  - Each of `command_buffer`, `dst_image`, and `src_buffer` must have been created, allocated,
///    or retrieved from the same [`VkDevice`]
///
/// # Host Synchronization
///  - Host access to `command_buffer` must be externally synchronized
///  - Host access to the [`VkCommandPool`] that `command_buffer` was allocated from must be
///    externally synchronized
///
/// Provided by [`VK_VERSION_1_0`]
pub type VkCmdCopyBufferToImage = unsafe extern "system" fn(
    command_buffer: VkCommandBuffer,
    src_buffer: VkBuffer,
    dst_image: VkImage,
    dst_image_layout: VkImageLayout,
    region_count: u32,
    regions: *const VkBufferImageCopy,
);

/// The name of [`VkCmdCopyBufferToImage`]
pub const VK_CMD_COPY_BUFFER_TO_IMAGE: &CStr = c"vkCmdCopyBufferToImage";
