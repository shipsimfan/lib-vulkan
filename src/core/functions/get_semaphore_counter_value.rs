use crate::{VkDevice, VkResult, VkSemaphore};
use std::ffi::CStr;

// rustdoc imports
#[allow(unused_imports)]
use crate::{VK_VERSION_1_2, VkSemaphoreType};

/// Query the current state of a timeline semaphore
///
/// # Parameters
///  - `device` is the logical device that owns the semaphore.
///  - `semaphore` is the handle of the semaphore to query.
///  - `value` is a pointer to a 64-bit integer value in which the current counter value of the
///    semaphore is returned.
///
/// # Valid Usage
///  - `semaphore` must have been created with a [`VkSemaphoreType`] of
///    [`VkSemaphoreType::Timeline`]
///
/// # Valid Usage (Implicit)
///  - `device` must be a valid [`VkDevice`] handle
///  - `semaphore` must be a valid [`VkSemaphore`] handle
///  - `value` must be a valid pointer to a [`u64`] value
///  - `semaphore` must have been created, allocated, or retrieved from `device`
///
/// # Return Codes
/// On success, this command returns:
///  - [`VkResult::VkSuccess`]
///
/// On failure, this command returns:
///  - [`VkResult::VkErrorDeviceLost`]
///  - [`VkResult::VkErrorOutOfDeviceMemory`]
///  - [`VkResult::VkErrorOutOfHostMemory`]
///  - [`VkResult::VkErrorUnknown`]
///  - [`VkResult::VkErrorValidationFailedExt`]
///
/// Provided by [`VK_VERSION_1_2`]
pub type VkGetSemaphoreCounterValue = unsafe extern "system" fn(
    device: VkDevice,
    semaphore: VkSemaphore,
    value: *mut u64,
) -> VkResult;

/// The name of [`VkGetSemaphoreCounterValue`]
pub const VK_GET_SEMAPHORE_COUNTER_VALUE: &CStr = c"vkGetSemaphoreCounterValue";
