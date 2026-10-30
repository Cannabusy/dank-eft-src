use std::ffi::c_void;

pub type Il2CppMethodPointer = *const c_void;
pub type InvokerMethod = unsafe extern "C" fn(
    Il2CppMethodPointer,
    *const MethodInfo,
    *mut c_void,
    *mut *mut c_void,
    *mut c_void,
);

#[repr(C)]
#[derive(Copy, Clone)]
pub struct VirtualInvokeData {
    pub method_ptr: Il2CppMethodPointer,
    pub method: *const MethodInfo,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct Il2CppType {
    pub data: *mut c_void,
    pub bits: u32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct Il2CppRuntimeInterfaceOffsetPair {
    pub interface_type: *mut Il2CppClass,
    pub offset: i32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct Il2CppClass1 {
    pub image: *mut Il2CppImage,
    pub gc_desc: *mut c_void,
    pub name: *const i8,
    pub namespaze: *const i8,
    pub byval_arg: Il2CppType,
    pub this_arg: Il2CppType,
    pub element_class: *mut Il2CppClass,
    pub cast_class: *mut Il2CppClass,
    pub declaring_type: *mut Il2CppClass,
    pub parent: *mut Il2CppClass,
    pub generic_class: *mut c_void,
    pub type_metadata_handle: *mut c_void,
    pub interop_data: *mut c_void,
    pub klass: *mut Il2CppClass,
    pub fields: *mut c_void,
    pub events: *mut c_void,
    pub properties: *mut c_void,
    pub methods: *mut *const MethodInfo,
    pub nested_types: *mut *mut Il2CppClass,
    pub implemented_interfaces: *mut *mut Il2CppClass,
    pub interface_offsets: *mut Il2CppRuntimeInterfaceOffsetPair,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct Il2CppClass2 {
    pub type_hierarchy: *mut *mut Il2CppClass,
    pub unity_user_data: *mut c_void,
    pub initialization_exception_gc_handle: u32,
    pub cctor_started: u32,
    pub cctor_finished: u32,
    pub cctor_thread: usize,
    pub generic_container_handle: *mut c_void,
    pub instance_size: u32,
    pub stack_slot_size: u32,
    pub actual_size: u32,
    pub element_size: u32,
    pub native_size: i32,
    pub static_fields_size: u32,
    pub thread_static_fields_size: u32,
    pub thread_static_fields_offset: i32,
    pub flags: u32,
    pub token: u32,
    pub method_count: u16,
    pub property_count: u16,
    pub field_count: u16,
    pub event_count: u16,
    pub nested_type_count: u16,
    pub vtable_count: u16,
    pub interfaces_count: u16,
    pub interface_offsets_count: u16,
    pub type_hierarchy_depth: u8,
    pub generic_recursion_depth: u8,
    pub rank: u8,
    pub minimum_alignment: u8,
    pub natural_alignment: u8,
    pub bitflags1: u8,
    pub bitflags2: u8,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct Il2CppClass {
    pub _1: Il2CppClass1,
    pub static_fields: *mut c_void,
    pub rgctx_data: *mut c_void,
    pub _2: Il2CppClass2,
    pub vtable: [VirtualInvokeData; 255],
}

const _: () = {
    assert!(std::mem::offset_of!(Il2CppClass, _1.fields) == 0x80);
    assert!(std::mem::offset_of!(Il2CppClass, _1.methods) == 0x98);
    assert!(std::mem::offset_of!(Il2CppClass, _1.nested_types) == 0xA0);
    assert!(std::mem::offset_of!(Il2CppClass, static_fields) == 0xB8);
    assert!(std::mem::offset_of!(Il2CppClass, _2.instance_size) == 0xF8);
    assert!(std::mem::offset_of!(Il2CppClass, _2.stack_slot_size) == 0xFC);
    assert!(std::mem::offset_of!(Il2CppClass, _2.flags) == 0x118);
    assert!(std::mem::offset_of!(Il2CppClass, _2.token) == 0x11C);
    assert!(std::mem::offset_of!(Il2CppClass, _2.method_count) == 0x120);
    assert!(std::mem::offset_of!(Il2CppClass, _2.property_count) == 0x122);
    assert!(std::mem::offset_of!(Il2CppClass, _2.field_count) == 0x124);
    assert!(std::mem::offset_of!(Il2CppClass, _2.event_count) == 0x126);
    assert!(std::mem::offset_of!(Il2CppClass, _2.nested_type_count) == 0x128);
    assert!(std::mem::offset_of!(Il2CppClass, _2.rank) == 0x132);
    assert!(std::mem::offset_of!(Il2CppClass, _2.bitflags1) == 0x135);
    assert!(std::mem::offset_of!(Il2CppClass, _2.bitflags2) == 0x136);
};

#[repr(C)]
#[derive(Copy, Clone)]
pub struct Il2CppObject {
    pub klass: *mut Il2CppClass,
    pub monitor: *mut c_void,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct Il2CppImage {
    pub name: *const i8,
    pub name_no_ext: *const i8,
    pub assembly: *mut c_void,
    pub custom_attribute_data: *mut c_void,
    pub custom_attribute_count: *mut c_void,
    pub type_start: *mut c_void,
    pub type_count: u32,
    pub exported_type_start: *mut c_void,
    pub exported_type_count: u32,
    pub custom_attribute_start: *mut c_void,
    pub custom_attribute_start_count: u32,
    pub entry_point_index: *mut c_void,
    pub name_to_class_hash_table: *mut c_void,
    pub token: u32,
    pub dynamic: u8,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct Il2CppAssembly {
    pub image: *mut Il2CppImage,
    pub token: u32,
    pub referenced_assembly_start: i32,
    pub referenced_assembly_count: i32,
    pub aname: *mut c_void,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct Il2CppDomain {
    pub domain: *mut c_void,
    pub setup_per_domain_state: *mut c_void,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct MethodInfo {
    pub method_pointer: Il2CppMethodPointer,
    pub virtual_method_pointer: Il2CppMethodPointer,
    pub invoker_method: Option<InvokerMethod>,
    pub name: *const i8,
    pub klass: *mut Il2CppClass,
    pub return_type: *const Il2CppType,
    pub parameters: *const *const Il2CppType,
    pub rgctx_or_metadata: *const c_void,
    pub generic_method_or_container: *const c_void,
    pub token: u32,
    pub flags: u16,
    pub iflags: u16,
    pub slot: u16,
    pub parameters_count: u8,
    pub bitflags: u8,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct Il2CppString {
    pub object: Il2CppObject,
    pub length: i32,
    pub chars: [u16; 1],
}

impl Il2CppString {
    pub unsafe fn to_rust_string(ptr: *const Il2CppString) -> Option<String> {
        if !crate::memory::ptr::is_valid_ptr(ptr) {
            return None;
        }
        let len = (*ptr).length;
        if !(0..=8192).contains(&len) {
            return None;
        }
        let slice = std::slice::from_raw_parts((*ptr).chars.as_ptr(), len as usize);
        Some(String::from_utf16_lossy(slice))
    }
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct Il2CppArrayHeader {
    pub obj: Il2CppObject,
    pub bounds: *mut c_void,
    pub max_length: usize,
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Vector2 {
    pub x: f32,
    pub y: f32,
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Vector3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vector3 {
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    pub fn length(&self) -> f32 {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }

    pub fn normalized(&self) -> Self {
        let len = self.length();
        if len > 1e-6 {
            Self::new(self.x / len, self.y / len, self.z / len)
        } else {
            Self::default()
        }
    }

    pub fn distance(&self, other: &Vector3) -> f32 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        let dz = self.z - other.z;
        (dx * dx + dy * dy + dz * dz).sqrt()
    }
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Quaternion {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

impl Quaternion {
    pub const fn identity() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            w: 1.0,
        }
    }

    pub fn mul(&self, rhs: &Quaternion) -> Quaternion {
        Quaternion {
            w: self.w * rhs.w - self.x * rhs.x - self.y * rhs.y - self.z * rhs.z,
            x: self.w * rhs.x + self.x * rhs.w + self.y * rhs.z - self.z * rhs.y,
            y: self.w * rhs.y - self.x * rhs.z + self.y * rhs.w + self.z * rhs.x,
            z: self.w * rhs.z + self.x * rhs.y - self.y * rhs.x + self.z * rhs.w,
        }
    }

    pub fn from_euler_deg(pitch_deg: f32, yaw_deg: f32, roll_deg: f32) -> Self {
        let p = pitch_deg.to_radians() * 0.5;
        let y = yaw_deg.to_radians() * 0.5;
        let r = roll_deg.to_radians() * 0.5;
        let (sin_p, cos_p) = p.sin_cos();
        let (sin_y, cos_y) = y.sin_cos();
        let (sin_r, cos_r) = r.sin_cos();
        Quaternion {
            w: cos_y * cos_p * cos_r + sin_y * sin_p * sin_r,
            x: cos_y * sin_p * cos_r + sin_y * cos_p * sin_r,
            y: sin_y * cos_p * cos_r - cos_y * sin_p * sin_r,
            z: cos_y * cos_p * sin_r - sin_y * sin_p * cos_r,
        }
    }
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct RaycastHit {
    pub point: Vector3,
    pub normal: Vector3,
    pub face_id: u32,
    pub distance: f32,
    pub uv: Vector2,
    pub collider_instance_id: i32,
}

