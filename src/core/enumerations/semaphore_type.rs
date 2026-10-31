// rustdoc imports
#[allow(unused_imports)]
use crate::{VK_VERSION_1_2, VkSemaphoreTypeCreateInfo};

/// Specifies the type of a semaphore object
///
/// Provided by [`VK_VERSION_1_2`]
#[repr(C)]
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VkSemaphoreType {
    /// [`VkSemaphoreType::Binary`] specifies a binary semaphore type that has a boolean payload
    /// indicating whether the semaphore is currently signaled or unsignaled. When created, the
    /// semaphore is in the unsignaled state.
    Binary = 0,

    /// [`VkSemaphoreType::Timeline`] specifies a timeline semaphore type that has a strictly
    /// increasing 64-bit unsigned integer payload indicating whether the semaphore is signaled
    /// with respect to a particular reference value. When created, the semaphore payload has the
    /// value given by the `initial_value` field of [`VkSemaphoreTypeCreateInfo`].
    Timeline = 1,
}
