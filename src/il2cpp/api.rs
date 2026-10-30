use crate::il2cpp::sigs::*;
use crate::il2cpp::types::*;
use crate::memory::pattern::find_pattern;
use crate::memory::pe::find_pe_export;
use crate::memory::ptr::{is_valid_address, is_valid_ptr};
use once_cell::sync::Lazy;
use parking_lot::Mutex;
use std::collections::HashMap;
use std::ffi::{c_void, CStr, CString};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use windows::core::PCSTR;
use windows::Win32::Foundation::HMODULE;
use windows::Win32::System::LibraryLoader::{GetModuleHandleA, GetProcAddress};

type FnDomainGet = unsafe extern "C" fn() -> *mut Il2CppDomain;
type FnDomainGetAssemblies =
    unsafe extern "C" fn(*mut c_void, *mut usize) -> *mut *mut Il2CppAssembly;
type FnClassGetMethods =
    unsafe extern "C" fn(*mut Il2CppClass, *mut *mut c_void) -> *const MethodInfo;
type FnImageGetClass = unsafe extern "C" fn(*mut Il2CppImage, usize) -> *mut Il2CppClass;
type FnImageGetClassCount = unsafe extern "C" fn(*mut Il2CppImage) -> usize;
type FnAssemblyGetImage = unsafe extern "C" fn(*mut Il2CppAssembly) -> *mut Il2CppImage;
type FnStringNew = unsafe extern "C" fn(*const i8) -> *mut Il2CppString;
type FnMonoStringNew = unsafe extern "C" fn(*mut Il2CppDomain, *const i8) -> *mut Il2CppString;
type FnThreadAttach = unsafe extern "C" fn(*mut Il2CppDomain);
type FnMethodGetParamName = unsafe extern "C" fn(*const MethodInfo, u32) -> *const i8;
type FnRuntimeInvoke = unsafe extern "C" fn(
    *const MethodInfo,
    *mut c_void,
    *mut *mut c_void,
    *mut *mut c_void,
) -> *mut Il2CppObject;
type FnRuntimeClassInit = unsafe extern "C" fn(*mut Il2CppClass);
type FnClassInstanceSize = unsafe extern "C" fn(*mut Il2CppClass) -> i32;
type FnClassGetNestedTypes =
    unsafe extern "C" fn(*mut Il2CppClass, *mut *mut c_void) -> *mut Il2CppClass;
type FnArrayNew = unsafe extern "C" fn(*mut Il2CppClass, usize) -> *mut Il2CppObject;
type FnFieldGetOffset = unsafe extern "C" fn(*mut c_void) -> usize;
type FnResolveIcall = unsafe extern "C" fn(*const i8) -> *const c_void;
type FnTypeGetObject = unsafe extern "C" fn(*const Il2CppType) -> *mut Il2CppObject;

static GAME_ASSEMBLY_HANDLE: AtomicUsize = AtomicUsize::new(0);
static ROOT_DOMAIN: AtomicUsize = AtomicUsize::new(0);
static INITIALIZED: AtomicBool = AtomicBool::new(false);

static FN_DOMAIN_GET: AtomicUsize = AtomicUsize::new(0);
static FN_DOMAIN_GET_ASSEMBLIES: AtomicUsize = AtomicUsize::new(0);
static FN_CLASS_FROM_NAME: AtomicUsize = AtomicUsize::new(0);
static FN_CLASS_GET_METHODS: AtomicUsize = AtomicUsize::new(0);
static FN_CLASS_GET_NESTED_TYPES: AtomicUsize = AtomicUsize::new(0);
static FN_CLASS_INSTANCE_SIZE: AtomicUsize = AtomicUsize::new(0);
static FN_IMAGE_GET_CLASS: AtomicUsize = AtomicUsize::new(0);
static FN_IMAGE_GET_CLASS_COUNT: AtomicUsize = AtomicUsize::new(0);
static FN_ASSEMBLY_GET_IMAGE: AtomicUsize = AtomicUsize::new(0);
static FN_STRING_NEW: AtomicUsize = AtomicUsize::new(0);
static FN_MONO_STRING_NEW: AtomicUsize = AtomicUsize::new(0);
static FN_THREAD_ATTACH: AtomicUsize = AtomicUsize::new(0);
static FN_METHOD_GET_PARAM_NAME: AtomicUsize = AtomicUsize::new(0);
static FN_RUNTIME_INVOKE: AtomicUsize = AtomicUsize::new(0);
static FN_RUNTIME_CLASS_INIT: AtomicUsize = AtomicUsize::new(0);
static FN_ARRAY_NEW: AtomicUsize = AtomicUsize::new(0);
static FN_FIELD_GET_OFFSET: AtomicUsize = AtomicUsize::new(0);
static FN_RESOLVE_ICALL: AtomicUsize = AtomicUsize::new(0);
static FN_TYPE_GET_OBJECT: AtomicUsize = AtomicUsize::new(0);

static CLASS_CACHE: Lazy<Mutex<HashMap<String, usize>>> = Lazy::new(|| Mutex::new(HashMap::new()));
static FIELD_OFFSET_CACHE: Lazy<Mutex<HashMap<(usize, &'static str), i32>>> =
    Lazy::new(|| Mutex::new(HashMap::new()));

pub fn game_assembly_base() -> usize {
    let cur = GAME_ASSEMBLY_HANDLE.load(Ordering::Relaxed);
    if cur != 0 {
        return cur;
    }
    unsafe {
        if let Ok(h) = GetModuleHandleA(PCSTR(b"GameAssembly.dll\0".as_ptr())) {
            let addr = h.0 as usize;
            if addr != 0 {
                GAME_ASSEMBLY_HANDLE.store(addr, Ordering::Relaxed);
                return addr;
            }
        }
    }
    0
}

pub fn root_domain() -> *mut Il2CppDomain {
    ROOT_DOMAIN.load(Ordering::Relaxed) as *mut Il2CppDomain
}

unsafe fn try_resolve(name: &str, exports: &[&str], pattern: Option<&str>) -> usize {
    let base = game_assembly_base();
    if base == 0 {
        return 0;
    }
    let h_mod = HMODULE(base as *mut c_void);

    // Layer 1: GetProcAddress
    for &exp in exports {
        if let Ok(c_exp) = CString::new(exp) {
            if let Some(proc) = GetProcAddress(h_mod, PCSTR(c_exp.as_ptr() as *const u8)) {
                let addr = proc as usize;
                crate::info!("[il2cpp] Resolved '{}' via export '{}' -> 0x{:X}", name, exp, addr);
                return addr;
            }
        }
    }

    // Layer 2: PE Export Table Walk
    for &exp in exports {
        if let Some(addr) = find_pe_export(h_mod, exp) {
            crate::info!(
                "[il2cpp] Resolved '{}' via PE export table '{}' -> 0x{:X}",
                name,
                exp,
                addr
            );
            return addr;
        }
    }

    // Layer 3: Byte pattern scan
    if let Some(pat) = pattern {
        if !pat.is_empty() {
            if let Some(addr) = find_pattern("GameAssembly.dll", pat) {
                crate::info!(
                    "[il2cpp] Resolved '{}' via pattern scan -> 0x{:X}",
                    name,
                    addr
                );
                return addr;
            }
        }
    }

    0
}

pub fn init() -> bool {
    if INITIALIZED.load(Ordering::Acquire) {
        return true;
    }

    let base = game_assembly_base();
    if base == 0 {
        crate::error!("[il2cpp] GameAssembly.dll handle not found");
        return false;
    }

    unsafe {
        let mut domain_get = try_resolve(
            "il2cpp_domain_get",
            &["il2cpp_domain_get", "mono_domain_get", "mono_get_root_domain"],
            Some(SIG_IL2CPP_DOMAIN_GET),
        );
        if domain_get == 0 {
            domain_get = try_resolve(
                "il2cpp_domain_get",
                &[],
                Some(SIG_IL2CPP_DOMAIN_GET_FALLBACK),
            );
        }
        FN_DOMAIN_GET.store(domain_get, Ordering::Release);

        let mut get_assemblies = try_resolve(
            "il2cpp_domain_get_assemblies",
            &[
                "il2cpp_domain_get_assemblies",
                "mono_domain_get_assemblies",
                "mono_domain_get_assemblies_iter",
            ],
            Some(SIG_IL2CPP_DOMAIN_GET_ASSEMBLIES),
        );
        if get_assemblies == 0 {
            get_assemblies = try_resolve(
                "il2cpp_domain_get_assemblies",
                &[],
                Some(SIG_IL2CPP_DOMAIN_GET_ASSEMBLIES_FALLBACK),
            );
        }
        FN_DOMAIN_GET_ASSEMBLIES.store(get_assemblies, Ordering::Release);

        FN_CLASS_FROM_NAME.store(
            try_resolve(
                "il2cpp_class_from_name",
                &["il2cpp_class_from_name", "mono_class_from_name"],
                Some(SIG_IL2CPP_CLASS_FROM_NAME),
            ),
            Ordering::Release,
        );

        // IMPORTANT: Resolve `mono_class_get_methods` FIRST!
        // In EFT's GameAssembly.dll, `il2cpp_class_get_methods` is gated by a TLS check and returns NULL,
        // whereas `mono_class_get_methods` directly initializes `klass->_1.methods` and iterates methods.
        FN_CLASS_GET_METHODS.store(
            try_resolve(
                "il2cpp_class_get_methods",
                &["mono_class_get_methods", "il2cpp_class_get_methods"],
                Some(SIG_IL2CPP_CLASS_GET_METHODS),
            ),
            Ordering::Release,
        );

        FN_CLASS_GET_NESTED_TYPES.store(
            try_resolve(
                "mono_class_get_nested_types",
                &["mono_class_get_nested_types"],
                None,
            ),
            Ordering::Release,
        );

        FN_CLASS_INSTANCE_SIZE.store(
            try_resolve(
                "mono_class_instance_size",
                &["mono_class_instance_size"],
                None,
            ),
            Ordering::Release,
        );

        FN_IMAGE_GET_CLASS.store(
            try_resolve(
                "il2cpp_image_get_class",
                &["il2cpp_image_get_class", "mono_image_get_class"],
                Some(SIG_IL2CPP_IMAGE_GET_CLASS),
            ),
            Ordering::Release,
        );

        FN_IMAGE_GET_CLASS_COUNT.store(
            try_resolve(
                "il2cpp_image_get_class_count",
                &[
                    "il2cpp_image_get_class_count",
                    "mono_image_get_class_count",
                    "mono_image_get_table_rows",
                ],
                Some(SIG_IL2CPP_IMAGE_GET_CLASS_COUNT),
            ),
            Ordering::Release,
        );

        FN_ASSEMBLY_GET_IMAGE.store(
            try_resolve(
                "il2cpp_assembly_get_image",
                &["il2cpp_assembly_get_image", "mono_assembly_get_image"],
                Some(SIG_IL2CPP_ASSEMBLY_GET_IMAGE),
            ),
            Ordering::Release,
        );

        let str_new = try_resolve(
            "il2cpp_string_new",
            &["il2cpp_string_new", "il2cpp_string_new_wrapper"],
            Some(SIG_IL2CPP_STRING_NEW),
        );
        if str_new != 0 {
            FN_STRING_NEW.store(str_new, Ordering::Release);
        } else {
            let mono_str = try_resolve("mono_string_new", &["mono_string_new"], None);
            FN_MONO_STRING_NEW.store(mono_str, Ordering::Release);
        }

        FN_THREAD_ATTACH.store(
            try_resolve(
                "il2cpp_thread_attach",
                &["il2cpp_thread_attach", "mono_thread_attach"],
                Some(SIG_IL2CPP_THREAD_ATTACH),
            ),
            Ordering::Release,
        );

        FN_METHOD_GET_PARAM_NAME.store(
            try_resolve(
                "il2cpp_method_get_param_name",
                &["il2cpp_method_get_param_name", "mono_method_get_param_names"],
                Some(SIG_IL2CPP_METHOD_GET_PARAM_NAME),
            ),
            Ordering::Release,
        );

        FN_RUNTIME_INVOKE.store(
            try_resolve(
                "il2cpp_runtime_invoke",
                &["il2cpp_runtime_invoke", "mono_runtime_invoke"],
                Some(SIG_IL2CPP_RUNTIME_INVOKE),
            ),
            Ordering::Release,
        );

        FN_RUNTIME_CLASS_INIT.store(
            try_resolve(
                "il2cpp_runtime_class_init",
                &["il2cpp_runtime_class_init", "mono_runtime_class_init"],
                None,
            ),
            Ordering::Release,
        );

        FN_ARRAY_NEW.store(
            try_resolve(
                "il2cpp_array_new",
                &[
                    "il2cpp_array_new",
                    "mono_array_new",
                    "il2cpp_array_new_specific",
                ],
                None,
            ),
            Ordering::Release,
        );

        FN_FIELD_GET_OFFSET.store(
            try_resolve(
                "il2cpp_field_get_offset",
                &["mono_field_get_offset", "il2cpp_field_get_offset"],
                None,
            ),
            Ordering::Release,
        );

        FN_RESOLVE_ICALL.store(
            try_resolve("il2cpp_resolve_icall", &["il2cpp_resolve_icall"], None),
            Ordering::Release,
        );

        FN_TYPE_GET_OBJECT.store(
            try_resolve(
                "il2cpp_type_get_object",
                &["il2cpp_type_get_object", "mono_type_get_object"],
                Some(SIG_IL2CPP_TYPE_GET_OBJECT),
            ),
            Ordering::Release,
        );

        if domain_get == 0 || get_assemblies == 0 {
            crate::error!("[il2cpp] Critical domain functions missing!");
            return false;
        }

        let fn_dom: FnDomainGet = std::mem::transmute(domain_get);
        let dom = fn_dom();
        if dom.is_null() {
            crate::error!("[il2cpp] il2cpp_domain_get returned null!");
            return false;
        }
        ROOT_DOMAIN.store(dom as usize, Ordering::Release);
        attach_current_thread();

        INITIALIZED.store(true, Ordering::Release);
        crate::info!("[il2cpp] Initialized successfully (root_domain={:p})", dom);
        true
    }
}

pub fn attach_current_thread() {
    let attach = FN_THREAD_ATTACH.load(Ordering::Relaxed);
    let dom = root_domain();
    if attach != 0 && !dom.is_null() {
        unsafe {
            let fn_attach: FnThreadAttach = std::mem::transmute(attach);
            fn_attach(dom);
        }
    }
}

pub fn runtime_class_init(klass: *mut Il2CppClass) {
    if !is_valid_ptr(klass) {
        return;
    }
    let addr = FN_RUNTIME_CLASS_INIT.load(Ordering::Relaxed);
    if addr != 0 {
        unsafe {
            let f: FnRuntimeClassInit = std::mem::transmute(addr);
            f(klass);
        }
    }
}

pub fn resolve_icall(name: &str) -> *const c_void {
    let addr = FN_RESOLVE_ICALL.load(Ordering::Relaxed);
    if addr == 0 {
        return std::ptr::null();
    }
    let Ok(c_name) = CString::new(name) else {
        return std::ptr::null();
    };
    unsafe {
        let f: FnResolveIcall = std::mem::transmute(addr);
        f(c_name.as_ptr())
    }
}

pub fn string_new(text: &str) -> *mut Il2CppString {
    let Ok(c_str) = CString::new(text) else {
        return std::ptr::null_mut();
    };
    unsafe {
        let addr = FN_STRING_NEW.load(Ordering::Relaxed);
        if addr != 0 {
            let f: FnStringNew = std::mem::transmute(addr);
            return f(c_str.as_ptr());
        }
        let mono_addr = FN_MONO_STRING_NEW.load(Ordering::Relaxed);
        let dom = root_domain();
        if mono_addr != 0 && !dom.is_null() {
            let f: FnMonoStringNew = std::mem::transmute(mono_addr);
            return f(dom, c_str.as_ptr());
        }
    }
    std::ptr::null_mut()
}

pub fn array_new(element_class: *mut Il2CppClass, length: usize) -> *mut Il2CppObject {
    if !is_valid_ptr(element_class) {
        return std::ptr::null_mut();
    }
    let addr = FN_ARRAY_NEW.load(Ordering::Relaxed);
    if addr == 0 {
        return std::ptr::null_mut();
    }
    unsafe {
        let f: FnArrayNew = std::mem::transmute(addr);
        f(element_class, length)
    }
}

pub fn type_object(namespace: &str, class_name: &str) -> *mut Il2CppObject {
    let addr = FN_TYPE_GET_OBJECT.load(Ordering::Relaxed);
    if addr == 0 {
        return std::ptr::null_mut();
    }
    let klass = find_class(namespace, class_name);
    if !is_valid_ptr(klass) {
        return std::ptr::null_mut();
    }
    unsafe {
        let f: FnTypeGetObject = std::mem::transmute(addr);
        f(&(*klass)._1.byval_arg)
    }
}

#[inline]
pub unsafe fn assembly_get_image(assembly: *mut Il2CppAssembly) -> *mut Il2CppImage {
    if !is_valid_ptr(assembly) {
        return std::ptr::null_mut();
    }
    let addr = FN_ASSEMBLY_GET_IMAGE.load(Ordering::Relaxed);
    if addr != 0 {
        let f: FnAssemblyGetImage = std::mem::transmute(addr);
        return f(assembly);
    }
    (*assembly).image
}

#[inline]
pub unsafe fn class_get_name(klass: *const Il2CppClass) -> Option<&'static str> {
    if !is_valid_ptr(klass) {
        return None;
    }
    let ptr = (*klass)._1.name;
    if !is_valid_ptr(ptr) {
        return None;
    }
    CStr::from_ptr(ptr).to_str().ok()
}

#[inline]
pub unsafe fn class_get_namespace(klass: *const Il2CppClass) -> &'static str {
    if !is_valid_ptr(klass) {
        return "";
    }
    let ptr = (*klass)._1.namespaze;
    if !is_valid_ptr(ptr) {
        return "";
    }
    CStr::from_ptr(ptr).to_str().unwrap_or("")
}

#[inline]
pub unsafe fn class_get_methods_direct(
    klass: *mut Il2CppClass,
    iter: &mut usize,
) -> *const MethodInfo {
    if !is_valid_ptr(klass) {
        return std::ptr::null();
    }
    let count = (*klass)._2.method_count as usize;
    let methods = (*klass)._1.methods;
    if !is_valid_ptr(methods) || *iter >= count {
        return std::ptr::null();
    }
    let m = *methods.add(*iter);
    *iter += 1;
    m
}

pub unsafe fn class_get_methods(
    klass: *mut Il2CppClass,
    iter: &mut *mut c_void,
) -> *const MethodInfo {
    let addr = FN_CLASS_GET_METHODS.load(Ordering::Relaxed);
    if addr != 0 {
        let f: FnClassGetMethods = std::mem::transmute(addr);
        return f(klass, iter);
    }
    let mut idx = *iter as usize;
    let res = class_get_methods_direct(klass, &mut idx);
    *iter = idx as *mut c_void;
    res
}

pub unsafe fn class_get_nested_types(
    klass: *mut Il2CppClass,
    iter: &mut usize,
) -> *mut Il2CppClass {
    if !is_valid_ptr(klass) {
        return std::ptr::null_mut();
    }
    let count = (*klass)._2.nested_type_count as usize;
    if count == 0 || *iter >= count {
        return std::ptr::null_mut();
    }
    let mut nested = (*klass)._1.nested_types;
    if !is_valid_ptr(nested) {
        let addr = FN_CLASS_GET_NESTED_TYPES.load(Ordering::Relaxed);
        if addr != 0 {
            let f: FnClassGetNestedTypes = std::mem::transmute(addr);
            let mut dummy: *mut c_void = std::ptr::null_mut();
            let _ = f(klass, &mut dummy);
        } else {
            let mut dummy: *mut c_void = std::ptr::null_mut();
            let _ = class_get_methods(klass, &mut dummy);
        }
        nested = (*klass)._1.nested_types;
    }
    if !is_valid_ptr(nested) {
        return std::ptr::null_mut();
    }
    let res = *nested.add(*iter);
    *iter += 1;
    res
}

#[inline]
pub unsafe fn method_get_name(method: *const MethodInfo) -> Option<&'static str> {
    if !is_valid_ptr(method) {
        return None;
    }
    let ptr = (*method).name;
    if !is_valid_ptr(ptr) {
        return None;
    }
    CStr::from_ptr(ptr).to_str().ok()
}

pub fn find_class(namespace: &str, name: &str) -> *mut Il2CppClass {
    if name.is_empty() {
        return std::ptr::null_mut();
    }

    let key = format!("{}::{}", namespace, name);
    if let Some(&cached) = CLASS_CACHE.lock().get(&key) {
        return cached as *mut Il2CppClass;
    }

    let dom = root_domain();
    let get_asm_addr = FN_DOMAIN_GET_ASSEMBLIES.load(Ordering::Relaxed);
    let get_cls_cnt_addr = FN_IMAGE_GET_CLASS_COUNT.load(Ordering::Relaxed);
    let get_cls_addr = FN_IMAGE_GET_CLASS.load(Ordering::Relaxed);

    if dom.is_null() || get_asm_addr == 0 || get_cls_cnt_addr == 0 || get_cls_addr == 0 {
        return std::ptr::null_mut();
    }

    unsafe {
        let fn_get_asm: FnDomainGetAssemblies = std::mem::transmute(get_asm_addr);
        let fn_get_cnt: FnImageGetClassCount = std::mem::transmute(get_cls_cnt_addr);
        let fn_get_cls: FnImageGetClass = std::mem::transmute(get_cls_addr);

        let mut asm_count: usize = 0;
        let assemblies = fn_get_asm(dom as *mut c_void, &mut asm_count);
        if !is_valid_ptr(assemblies) || asm_count == 0 {
            return std::ptr::null_mut();
        }

        for i in 0..asm_count {
            let asm = *assemblies.add(i);
            if !is_valid_ptr(asm) {
                continue;
            }
            let img = assembly_get_image(asm);
            if !is_valid_ptr(img) {
                continue;
            }

            let cls_count = fn_get_cnt(img);
            for j in 0..cls_count {
                let klass = fn_get_cls(img, j);
                if !is_valid_ptr(klass) {
                    continue;
                }
                let Some(k_name) = class_get_name(klass) else {
                    continue;
                };
                if k_name != name {
                    continue;
                }
                let k_ns = class_get_namespace(klass);
                if k_ns == namespace {
                    CLASS_CACHE.lock().insert(key, klass as usize);
                    return klass;
                }
            }
        }
    }

    std::ptr::null_mut()
}

pub fn find_nested_class(namespace: &str, nested_name: &str, parent_class: &str) -> *mut Il2CppClass {
    let parent = find_class(namespace, parent_class);
    if is_valid_ptr(parent) {
        unsafe {
            let mut iter = 0usize;
            loop {
                let klass = class_get_nested_types(parent, &mut iter);
                if klass.is_null() {
                    break;
                }
                if let Some(n) = class_get_name(klass) {
                    if n == nested_name || n.ends_with(&format!(".{}", nested_name)) {
                        return klass;
                    }
                }
            }
        }
    }
    // Fallback: search by declaring class name across all assemblies
    let decl = find_declaring_class(parent_class, nested_name);
    if is_valid_ptr(decl) {
        return decl;
    }
    // Fallback: check classes registered as Parent.Nested or Parent+Nested
    let candidate1 = find_class("", &format!("{}.{}", parent_class, nested_name));
    if is_valid_ptr(candidate1) {
        return candidate1;
    }
    let candidate2 = find_class(namespace, &format!("{}.{}", parent_class, nested_name));
    if is_valid_ptr(candidate2) {
        return candidate2;
    }
    std::ptr::null_mut()
}

pub fn find_nested_class_by_prefix(
    parent: *mut Il2CppClass,
    prefix: &str,
) -> *mut Il2CppClass {
    if !is_valid_ptr(parent) {
        return std::ptr::null_mut();
    }
    unsafe {
        let mut iter = 0usize;
        loop {
            let klass = class_get_nested_types(parent, &mut iter);
            if klass.is_null() {
                break;
            }
            if let Some(n) = class_get_name(klass) {
                if n.starts_with(prefix) {
                    return klass;
                }
            }
        }
    }
    // Fallback: scan assemblies by parent declaring type
    let parent_name = unsafe { class_get_name(parent) };
    if let Some(p_name) = parent_name {
        let dom = root_domain();
        let get_asm_addr = FN_DOMAIN_GET_ASSEMBLIES.load(Ordering::Relaxed);
        let get_cls_cnt_addr = FN_IMAGE_GET_CLASS_COUNT.load(Ordering::Relaxed);
        let get_cls_addr = FN_IMAGE_GET_CLASS.load(Ordering::Relaxed);
        if !dom.is_null() && get_asm_addr != 0 && get_cls_cnt_addr != 0 && get_cls_addr != 0 {
            unsafe {
                let fn_get_asm: FnDomainGetAssemblies = std::mem::transmute(get_asm_addr);
                let fn_get_cnt: FnImageGetClassCount = std::mem::transmute(get_cls_cnt_addr);
                let fn_get_cls: FnImageGetClass = std::mem::transmute(get_cls_addr);
                let mut asm_count: usize = 0;
                let assemblies = fn_get_asm(dom as *mut c_void, &mut asm_count);
                if is_valid_ptr(assemblies) && asm_count > 0 {
                    for i in 0..asm_count {
                        let asm = *assemblies.add(i);
                        if !is_valid_ptr(asm) {
                            continue;
                        }
                        let img = assembly_get_image(asm);
                        if !is_valid_ptr(img) {
                            continue;
                        }
                        let cls_count = fn_get_cnt(img);
                        for j in 0..cls_count {
                            let klass = fn_get_cls(img, j);
                            if !is_valid_ptr(klass) {
                                continue;
                            }
                            let Some(k_name) = class_get_name(klass) else {
                                continue;
                            };
                            let matches_prefix = k_name.starts_with(prefix)
                                || k_name.contains(&format!(".{}", prefix));
                            if !matches_prefix {
                                continue;
                            }
                            let decl = (*klass)._1.declaring_type;
                            if is_valid_ptr(decl) {
                                if let Some(d_name) = class_get_name(decl) {
                                    if d_name == p_name {
                                        return klass;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    std::ptr::null_mut()
}

pub fn get_method_code_from_class(
    klass: *mut Il2CppClass,
    method_name: &str,
    arg_count: i32,
) -> usize {
    if !is_valid_ptr(klass) {
        return 0;
    }
    let mi = find_method_in_class(klass, method_name, arg_count);
    method_code_from_info(mi)
}

pub fn find_declaring_class(declaring_name: &str, nested_name: &str) -> *mut Il2CppClass {
    let dom = root_domain();
    let get_asm_addr = FN_DOMAIN_GET_ASSEMBLIES.load(Ordering::Relaxed);
    let get_cls_cnt_addr = FN_IMAGE_GET_CLASS_COUNT.load(Ordering::Relaxed);
    let get_cls_addr = FN_IMAGE_GET_CLASS.load(Ordering::Relaxed);

    if dom.is_null() || get_asm_addr == 0 || get_cls_cnt_addr == 0 || get_cls_addr == 0 {
        return std::ptr::null_mut();
    }

    unsafe {
        let fn_get_asm: FnDomainGetAssemblies = std::mem::transmute(get_asm_addr);
        let fn_get_cnt: FnImageGetClassCount = std::mem::transmute(get_cls_cnt_addr);
        let fn_get_cls: FnImageGetClass = std::mem::transmute(get_cls_addr);

        let mut asm_count: usize = 0;
        let assemblies = fn_get_asm(dom as *mut c_void, &mut asm_count);
        if !is_valid_ptr(assemblies) || asm_count == 0 {
            return std::ptr::null_mut();
        }

        for i in 0..asm_count {
            let asm = *assemblies.add(i);
            if !is_valid_ptr(asm) {
                continue;
            }
            let img = assembly_get_image(asm);
            if !is_valid_ptr(img) {
                continue;
            }
            let cls_count = fn_get_cnt(img);
            for j in 0..cls_count {
                let klass = fn_get_cls(img, j);
                if !is_valid_ptr(klass) {
                    continue;
                }
                let Some(k_name) = class_get_name(klass) else {
                    continue;
                };
                if k_name != nested_name && !k_name.ends_with(&format!(".{}", nested_name)) {
                    continue;
                }
                let decl = (*klass)._1.declaring_type;
                if is_valid_ptr(decl) {
                    if let Some(d_name) = class_get_name(decl) {
                        if d_name == declaring_name
                            || d_name.ends_with(&format!(".{}", declaring_name))
                        {
                            return klass;
                        }
                    }
                }
            }
        }
    }
    std::ptr::null_mut()
}

fn translate_method_name<'a>(class_name: &str, method_name: &'a str) -> &'a str {
    match (class_name, method_name) {
        ("GUISounds", "PlayMenuBackgroundMusicDelayed") => "PlayMenuAudioDelayed",
        ("GUISounds", "StopMenuBackgroundMusicWithDelay") => "StopMenuAudio",
        ("LocationConditionsPanel", "InitZombieEvent") => "UpdateSeasonalInfectionInfo",
        ("MatchmakerOfflineRaidScreen", "IsOfflineModeUnavailableForLocation") => {
            "IsTrainingUnavailableForLocation"
        }
        _ => method_name,
    }
}

pub fn find_method_in_class(
    mut klass: *mut Il2CppClass,
    method_name: &str,
    arg_count: i32,
) -> *const MethodInfo {
    unsafe {
        while is_valid_ptr(klass) {
            let cls_name = class_get_name(klass).unwrap_or("");
            let remapped = translate_method_name(cls_name, method_name);
            let mut iter: *mut c_void = std::ptr::null_mut();
            loop {
                let m = class_get_methods(klass, &mut iter);
                if !is_valid_ptr(m) {
                    break;
                }
                if let Some(name) = method_get_name(m) {
                    if name == remapped || name == method_name {
                        if arg_count == -1 || (*m).parameters_count as i32 == arg_count {
                            return m;
                        }
                    }
                }
            }
            klass = (*klass)._1.parent;
        }
    }
    std::ptr::null()
}

pub fn method_info(
    namespace: &str,
    class_name: &str,
    method_name: &str,
    arg_count: i32,
) -> *const MethodInfo {
    let klass = find_class(namespace, class_name);
    if !is_valid_ptr(klass) {
        return std::ptr::null();
    }
    find_method_in_class(klass, method_name, arg_count)
}

pub fn method_info_with_param_name(
    namespace: &str,
    class_name: &str,
    method_name: &str,
    arg_count: i32,
    param_index: u32,
    expected_param_name: &str,
) -> *const MethodInfo {
    let klass = find_class(namespace, class_name);
    if !is_valid_ptr(klass) {
        return std::ptr::null();
    }
    let param_fn_addr = FN_METHOD_GET_PARAM_NAME.load(Ordering::Relaxed);
    unsafe {
        let mut iter: *mut c_void = std::ptr::null_mut();
        loop {
            let m = class_get_methods(klass, &mut iter);
            if !is_valid_ptr(m) {
                break;
            }
            if let Some(name) = method_get_name(m) {
                if name == method_name {
                    if arg_count != -1 && (*m).parameters_count as i32 != arg_count {
                        continue;
                    }
                    if param_fn_addr != 0 && !expected_param_name.is_empty() {
                        let fn_param: FnMethodGetParamName = std::mem::transmute(param_fn_addr);
                        let p_ptr = fn_param(m, param_index);
                        if !is_valid_ptr(p_ptr) {
                            continue;
                        }
                        if let Ok(p_str) = CStr::from_ptr(p_ptr).to_str() {
                            if p_str != expected_param_name {
                                continue;
                            }
                        }
                    }
                    return m;
                }
            }
        }
    }
    std::ptr::null()
}

pub fn resolve_method_code(
    namespace: &str,
    class_name: &str,
    method_name: &str,
    arg_count: i32,
) -> usize {
    let mi = method_info(namespace, class_name, method_name, arg_count);
    method_code_from_info(mi)
}

pub fn resolve_nested_method_code(
    namespace: &str,
    nested_name: &str,
    parent_class: &str,
    method_name: &str,
    arg_count: i32,
) -> usize {
    let mut klass = find_nested_class(namespace, nested_name, parent_class);
    if !is_valid_ptr(klass) {
        klass = find_declaring_class(parent_class, nested_name);
    }
    if !is_valid_ptr(klass) {
        klass = find_class(namespace, &format!("{}.{}", parent_class, nested_name));
    }
    if !is_valid_ptr(klass) {
        klass = find_class("", &format!("{}.{}", parent_class, nested_name));
    }
    if !is_valid_ptr(klass) {
        return 0;
    }
    let mut mi = find_method_in_class(klass, method_name, arg_count);
    if mi.is_null() && arg_count != -1 {
        mi = find_method_in_class(klass, method_name, -1);
    }
    method_code_from_info(mi)
}

#[inline]
pub fn method_code_from_info(mi: *const MethodInfo) -> usize {
    if !is_valid_ptr(mi) {
        return 0;
    }
    unsafe {
        let ptr = (*mi).method_pointer as usize;
        if ptr != 0 {
            ptr
        } else {
            (*mi).virtual_method_pointer as usize
        }
    }
}

pub unsafe fn invoke(
    method: *const MethodInfo,
    instance: *mut c_void,
    params: *mut *mut c_void,
) -> *mut Il2CppObject {
    if !is_valid_ptr(method) {
        return std::ptr::null_mut();
    }

    let invoke_addr = FN_RUNTIME_INVOKE.load(Ordering::Relaxed);
    if invoke_addr != 0 {
        let f: FnRuntimeInvoke = std::mem::transmute(invoke_addr);
        let mut exc: *mut c_void = std::ptr::null_mut();
        let ret = f(method, instance, params, &mut exc);
        if !exc.is_null() {
            return std::ptr::null_mut();
        }
        return ret;
    }

    if let Some(invoker) = (*method).invoker_method {
        if !(*method).method_pointer.is_null() {
            let mut ret: *mut Il2CppObject = std::ptr::null_mut();
            invoker(
                (*method).method_pointer,
                method,
                instance,
                params,
                &mut ret as *mut _ as *mut c_void,
            );
            return ret;
        }
    }

    std::ptr::null_mut()
}

pub fn find_field(mut klass: *mut Il2CppClass, field_name: &str) -> *mut c_void {
    unsafe {
        while is_valid_ptr(klass) {
            let count = (*klass)._2.field_count as usize;
            if count > 0 {
                let mut fields = (*klass)._1.fields as usize;
                if !is_valid_address(fields) {
                    let inst_size_addr = FN_CLASS_INSTANCE_SIZE.load(Ordering::Relaxed);
                    if inst_size_addr != 0 {
                        let f: FnClassInstanceSize = std::mem::transmute(inst_size_addr);
                        let _ = f(klass);
                    } else {
                        runtime_class_init(klass);
                    }
                    fields = (*klass)._1.fields as usize;
                }
                if is_valid_address(fields) {
                    for i in 0..count {
                        let f = fields + i * 0x20; // sizeof(FieldInfo) == 0x20 in IL2CPP
                        if let Some(fn_ptr) = crate::memory::ptr::read_val::<*const i8>(f) {
                            if is_valid_ptr(fn_ptr) {
                                if let Ok(s) = CStr::from_ptr(fn_ptr).to_str() {
                                    if s == field_name {
                                        return f as *mut c_void;
                                    }
                                }
                            }
                        }
                    }
                }
            }
            klass = (*klass)._1.parent;
        }
    }
    std::ptr::null_mut()
}

pub fn get_field_offset(klass: *mut Il2CppClass, field_name: &'static str) -> Option<usize> {
    if !is_valid_ptr(klass) {
        return None;
    }
    let key = (klass as usize, field_name);
    if let Some(&off) = FIELD_OFFSET_CACHE.lock().get(&key) {
        return if off >= 0 { Some(off as usize) } else { None };
    }

    let field_ptr = find_field(klass, field_name);
    if field_ptr.is_null() {
        FIELD_OFFSET_CACHE.lock().insert(key, -1);
        return None;
    }

    let offset = unsafe {
        let fn_off_addr = FN_FIELD_GET_OFFSET.load(Ordering::Relaxed);
        if fn_off_addr != 0 {
            let f: FnFieldGetOffset = std::mem::transmute(fn_off_addr);
            f(field_ptr) as i32
        } else {
            *((field_ptr as usize + 0x18) as *const i32)
        }
    };

    FIELD_OFFSET_CACHE.lock().insert(key, offset);
    if offset >= 0 {
        Some(offset as usize)
    } else {
        None
    }
}

/// Dynamically resolves and reads a field from a managed Il2CppObject instance.
#[inline]
pub unsafe fn read_obj_field<T: Copy>(obj: usize, field_name: &'static str) -> Option<T> {
    if !is_valid_address(obj) {
        return None;
    }
    let klass = *(obj as *const *mut Il2CppClass);
    let offset = get_field_offset(klass, field_name)?;
    crate::memory::ptr::read_val::<T>(obj + offset)
}

/// Dynamically resolves and writes a field on a managed Il2CppObject instance.
#[inline]
pub unsafe fn write_obj_field<T: Copy>(obj: usize, field_name: &'static str, val: T) -> bool {
    if !is_valid_address(obj) {
        return false;
    }
    let klass = *(obj as *const *mut Il2CppClass);
    let Some(offset) = get_field_offset(klass, field_name) else {
        return false;
    };
    crate::memory::ptr::write_val::<T>(obj + offset, val)
}

/// Reads a static field by name from an Il2CppClass.
#[inline]
pub unsafe fn read_static_field<T: Copy>(
    klass: *mut Il2CppClass,
    field_name: &'static str,
) -> Option<T> {
    if !is_valid_ptr(klass) {
        return None;
    }
    let mut sf = (*klass).static_fields as usize;
    if !is_valid_address(sf) {
        runtime_class_init(klass);
        sf = (*klass).static_fields as usize;
        if !is_valid_address(sf) {
            return None;
        }
    }
    let offset = get_field_offset(klass, field_name)?;
    crate::memory::ptr::read_val::<T>(sf + offset)
}

/// Writes a static field by name on an Il2CppClass.
#[inline]
pub unsafe fn write_static_field<T: Copy>(
    klass: *mut Il2CppClass,
    field_name: &'static str,
    val: T,
) -> bool {
    if !is_valid_ptr(klass) {
        return false;
    }
    let mut sf = (*klass).static_fields as usize;
    if !is_valid_address(sf) {
        runtime_class_init(klass);
        sf = (*klass).static_fields as usize;
        if !is_valid_address(sf) {
            return false;
        }
    }
    let Some(offset) = get_field_offset(klass, field_name) else {
        return false;
    };
    crate::memory::ptr::write_val::<T>(sf + offset, val)
}

/// Multi-candidate field reader: tries each candidate field name in order and returns the first match.
/// Resilient against BSG renaming backing fields across game updates.
#[inline]
pub unsafe fn read_obj_field_any<T: Copy>(
    obj: usize,
    candidates: &[&'static str],
) -> Option<T> {
    if !is_valid_address(obj) {
        return None;
    }
    let klass = *(obj as *const *mut Il2CppClass);
    for &name in candidates {
        if let Some(offset) = get_field_offset(klass, name) {
            if let Some(val) = crate::memory::ptr::read_val::<T>(obj + offset) {
                return Some(val);
            }
        }
    }
    None
}

/// Multi-candidate field writer: writes to the first matching field candidate on `obj`.
#[inline]
pub unsafe fn write_obj_field_any<T: Copy>(
    obj: usize,
    candidates: &[&'static str],
    val: T,
) -> bool {
    if !is_valid_address(obj) {
        return false;
    }
    let klass = *(obj as *const *mut Il2CppClass);
    for &name in candidates {
        if let Some(offset) = get_field_offset(klass, name) {
            return crate::memory::ptr::write_val::<T>(obj + offset, val);
        }
    }
    false
}

/// Multi-candidate method resolver: tries each `(namespace, class_name, method_name, arg_count)` descriptor
/// in order and returns the first valid method code pointer.
pub fn resolve_method_any(candidates: &[(&str, &str, &str, i32)]) -> usize {
    for &(ns, cls, m, args) in candidates {
        let addr = resolve_method_code(ns, cls, m, args);
        if addr != 0 {
            return addr;
        }
    }
    0
}


