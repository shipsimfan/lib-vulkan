use crate::{VkSemaphoreType, VkStructureType, util::NextChain};
use std::{ffi::c_void, ptr::null};

// rustdoc imports
#[allow(unused_imports)]
use crate::{VK_VERSION_1_2, VkSemaphoreCreateInfo};

/// Structure specifying the type of a newly created semaphore
///
/// # Description
/// To create a semaphore of a specific type, add a [`VkSemaphoreTypeCreateInfo`] structure to the
/// [`VkSemaphoreCreateInfo::next`] chain.
///
/// If no [`VkSemaphoreTypeCreateInfo`] structure is included in the `next` chain of
/// [`VkSemaphoreCreateInfo`], then the created semaphore will have a default [`VkSemaphoreType`]
/// of [`VkSemaphoreType::Binary`].
///
/// Provided by [`VK_VERSION_1_2`]
#[repr(C)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VkSemaphoreTypeCreateInfo {
    /// `r#type` is a [`VkStructureType`] value identifying this structure.
    ///
    /// # Valid Usage (Implicit)
    ///  - `r#type` must be [`VkStructureType::SemaphoreTypeCreateInfo`]
    pub r#type: VkStructureType,

    /// `next` is [`null`] or a pointer to a structure extending this structure.
    pub next: *const c_void,

    /// `semaphore_type` is a [`VkSemaphoreType`] value specifying the type of the semaphore.
    ///
    /// # Valid Usage
    ///  - If the `timeline_semaphore` feature is not enabled, `semaphore_type` must not equal
    ///    [`VkSemaphoreType::Timeline`]
    ///
    /// # Valid Usage (Implicit)
    ///  - `semaphore_type` must be a valid [`VkSemaphoreType`] value
    pub semaphore_type: VkSemaphoreType,

    /// `initial_value` is the initial payload value if `semaphore_type` is
    /// [`VkSemaphoreType::Timeline`].
    ///
    /// # Valid Usage
    ///  - If `semaphore_type` is [`VkSemaphoreType::Binary`], `initial_value` must be zero
    pub initial_value: u64,
}

const impl Default for VkSemaphoreTypeCreateInfo {
    fn default() -> Self {
        VkSemaphoreTypeCreateInfo {
            r#type: VkStructureType::SemaphoreTypeCreateInfo,
            next: null(),
            semaphore_type: VkSemaphoreType::Binary,
            initial_value: 0,
        }
    }
}

impl NextChain for VkSemaphoreTypeCreateInfo {
    fn structure_type(&self) -> VkStructureType {
        self.r#type
    }

    fn next(&self) -> *const c_void {
        self.next
    }

    fn as_ptr(&self) -> *const c_void {
        (self as *const Self).cast()
    }

    fn set_next(&mut self, next: Option<&dyn NextChain>) {
        self.next = next.map_or(null(), |n| n.as_ptr());
    }
}
