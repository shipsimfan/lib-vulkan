use crate::{VkStructureType, util::NextChain};
use std::{ffi::c_void, ptr::null};

// rustdoc imports
#[allow(unused_imports)]
use crate::{VK_VERSION_1_2, VkSemaphoreType, VkSubmitInfo};

/// Structure specifying signal and wait values for timeline semaphores
///
/// # Description
/// If the semaphore in [`VkSubmitInfo::wait_semaphores`] or [`VkSubmitInfo::signal_semaphores`]
/// corresponding to an entry in `wait_semaphore_values` or `signal_semaphore_values` respectively
/// was not created with a [`VkSemaphoreType`] of [`VkSemaphoreType::Timeline`], the implementation
/// must ignore the value in the `wait_semaphore_values` or `signal_semaphore_values` entry.
///
/// Provided by [`VK_VERSION_1_2`]
#[repr(C)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VkTimelineSemaphoreSubmitInfo {
    /// `r#type` is a [`VkStructureType`] value identifying this structure.
    ///
    /// # Valid Usage (Implicit)
    ///  - `r#type` must be [`VkStructureType::TimelineSemaphoreSubmitInfo`]
    pub r#type: VkStructureType,

    /// `next` is [`null`] or a pointer to a structure extending this structure.
    pub next: *const c_void,

    /// `wait_semaphore_value_count` is the number of semaphore wait values specified in
    /// `wait_semaphore_values`.
    pub wait_semaphore_value_count: u32,

    /// `wait_semaphore_values` is a pointer to an array of `wait_semaphore_value_count` values for
    /// the corresponding semaphores in [`VkSubmitInfo::wait_semaphores`] to wait for.
    ///
    /// # Valid Usage (Implicit)
    ///  - If `wait_semaphore_value_count` is not 0, `wait_semaphore_values` must be a valid
    ///    pointer to an array of `wait_semaphore_value_count` [`u64`] values
    pub wait_semaphore_values: *const u64,

    /// `signal_semaphore_value_count` is the number of semaphore signal values specified in
    /// `signal_semaphore_values`.
    pub signal_semaphore_value_count: u32,

    /// `signal_semaphore_values` is a pointer to an array of `signal_semaphore_value_count` values
    /// for the corresponding semaphores in [`VkSubmitInfo::signal_semaphores`] to set when
    /// signaled.
    ///
    /// # Valid Usage (Implicit)
    ///  - If `signal_semaphore_value_count` is not 0, `signal_semaphore_values` must be a valid
    ///    pointer to an array of `signal_semaphore_value_count` [`u64`] values
    pub signal_semaphore_values: *const u64,
}

const impl Default for VkTimelineSemaphoreSubmitInfo {
    fn default() -> Self {
        VkTimelineSemaphoreSubmitInfo {
            r#type: VkStructureType::TimelineSemaphoreSubmitInfo,
            next: null(),
            wait_semaphore_value_count: 0,
            wait_semaphore_values: null(),
            signal_semaphore_value_count: 0,
            signal_semaphore_values: null(),
        }
    }
}

impl NextChain for VkTimelineSemaphoreSubmitInfo {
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
