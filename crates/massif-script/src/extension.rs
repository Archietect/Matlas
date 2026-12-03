//! Extensions: packages of Luau code (kind `extension`) that add to Massif.
//! In this version an extension may register an **export hook**, run on
//! every chunk while a world is exported to Minecraft, which reads the chunk
//! and adds NBT fields to it (see [`massif_anvil::hooks`]).
//!
//! The entry runs in the same sandbox as scripts (no files, no network, no
//! programs, the globals read-only), with a budget of time and memory per
//! call. Its globals:
//!
//! * `massif.version`, `massif.on_export_chunk(function(chunk) … end,
//!   { round_water_up = true })` (the options are optional);
//! * `nbt.byte`, `short`, `int`, `long`, `float`, `double`, `string`,
//!   `byte_array`, `int_array`, `long_array`, `list` and `compound`, which
//!   make the values a hook writes;
//! * `print`, to Massif's log.
//!
//! A hook runs on many threads at once: each has its own Luau state, made
//! the first time the thread runs the hook, so a hook keeps nothing from
//! one chunk to the next that it can count on.

use massif_anvil::hooks::{ChunkHook, ChunkView, Tag};
use mlua::{Function, Lua, Table, UserData, Value, VmState};
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

/// The longest a hook may take on one chunk.
const CALL_BUDGET: Duration = Duration::from_secs(5);
/// The most memory one Luau state of a hook may use.
const MEMORY: usize = 256 << 20;
/// Where the entry's registered hook is kept.
const HOOK_KEY: &str = "massif.export_chunk";
/// And its `round_water_up` option.
const ROUND_KEY: &str = "massif.round_water_up";

/// An extension's code, loaded from its package.
#[derive(Debug, Clone)]
pub struct Extension {
    /// Its package's id and name.
    pub id: String,
    pub name: String,
    /// The entry's file name and source.
    pub file: String,
    pub source: String,
}

/// What an extension's entry registers.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Registered {
    pub export_hook: bool,
    /// The hook's `round_water_up` option.
    pub round_water_up: bool,
}

impl Extension {
    /// The extension in package folder `dir`, its entry `entry`.
    pub fn load(id: &str, name: &str, dir: &Path, entry: &str) -> Result<Extension, String> {
        let path = dir.join(entry);
        let source = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(Extension { id: id.into(), name: name.into(), file: entry.into(), source })
    }

    /// Run the entry once and tell what it registers, or why it fails.
    pub fn probe(&self) -> Result<Registered, String> {
        let lua = start(self)?;
        Ok(Registered { export_hook: lua.named_registry_value::<Option<Function>>(HOOK_KEY).ok().flatten().is_some(), round_water_up: lua.named_registry_value::<Option<bool>>(ROUND_KEY).ok().flatten().unwrap_or(false) })
    }

    /// Its export hook, if its entry registers one.
    pub fn export_hook(&self) -> Result<Option<Arc<dyn ChunkHook>>, String> {
        let r = self.probe()?;
        if !r.export_hook {
            return Ok(None);
        }
        static NEXT: AtomicU64 = AtomicU64::new(1);
        Ok(Some(Arc::new(ExportHook { ext: self.clone(), key: NEXT.fetch_add(1, Ordering::Relaxed), round_water_up: r.round_water_up })))
    }
}

/// A Luau state for `ext`, its entry run.
fn start(ext: &Extension) -> Result<Lua, String> {
    let lua = Lua::new();
    let _ = lua.set_memory_limit(MEMORY);
    let deadline = Arc::new(std::sync::Mutex::new(Instant::now() + CALL_BUDGET));
    lua.set_app_data(deadline.clone());
    lua.set_interrupt(move |_| {
        if Instant::now() > *deadline.lock().unwrap() {
            Err(mlua::Error::RuntimeError(format!("took longer than {} seconds", CALL_BUDGET.as_secs())))
        } else {
            Ok(VmState::Continue)
        }
    });
    install(&lua, &ext.name).and_then(|_| lua.sandbox(true)).map_err(|e| format!("Massif's scripting could not start: {e}"))?;
    lua.load(&ext.source).set_name(format!("={}", ext.file)).exec().map_err(|e| e.to_string())?;
    Ok(lua)
}

/// An NBT value made in Luau.
#[derive(Clone)]
struct NbtValue(Tag);

impl UserData for NbtValue {}

fn to_tag(v: Value) -> mlua::Result<Tag> {
    Ok(match v {
        Value::UserData(u) => u.borrow::<NbtValue>()?.0.clone(),
        Value::Integer(i) => Tag::Int(i as i32),
        Value::Number(n) => Tag::Double(n),
        Value::Boolean(b) => Tag::Byte(b as i8),
        Value::String(s) => Tag::String(s.to_str()?.to_owned()),
        Value::Table(t) => compound(t)?,
        other => return Err(mlua::Error::RuntimeError(format!("cannot write {} as NBT", other.type_name()))),
    })
}

/// A table as a compound, its fields in the order of their names.
fn compound(t: Table) -> mlua::Result<Tag> {
    let mut fields = Vec::new();
    for pair in t.pairs::<String, Value>() {
        let (k, v) = pair?;
        fields.push((k, to_tag(v)?));
    }
    fields.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(Tag::Compound(fields))
}

fn numbers<T>(t: Table, f: impl Fn(f64) -> T) -> mlua::Result<Vec<T>> {
    t.sequence_values::<f64>().map(|v| v.map(&f)).collect()
}

/// The globals of an extension: `massif`, `nbt`, `print`.
fn install(lua: &Lua, name: &str) -> mlua::Result<()> {
    let g = lua.globals();
    let massif = lua.create_table()?;
    massif.set("version", env!("CARGO_PKG_VERSION"))?;
    massif.set(
        "on_export_chunk",
        lua.create_function(|lua, (f, options): (Function, Option<Table>)| {
            if lua.named_registry_value::<Option<Function>>(HOOK_KEY)?.is_some() {
                return Err(mlua::Error::RuntimeError("an extension registers one export hook".into()));
            }
            let round = options.map(|o| o.get::<Option<bool>>("round_water_up")).transpose()?.flatten().unwrap_or(false);
            lua.set_named_registry_value(ROUND_KEY, round)?;
            lua.set_named_registry_value(HOOK_KEY, f)
        })?,
    )?;
    g.set("massif", massif)?;
    let nbt = lua.create_table()?;
    let tag = |lua: &Lua, f: fn(f64) -> Tag| lua.create_function(move |_, n: f64| Ok(NbtValue(f(n))));
    nbt.set("byte", tag(lua, |n| Tag::Byte(n as i8))?)?;
    nbt.set("short", tag(lua, |n| Tag::Short(n as i16))?)?;
    nbt.set("int", tag(lua, |n| Tag::Int(n as i32))?)?;
    nbt.set("long", tag(lua, |n| Tag::Long(n as i64))?)?;
    nbt.set("float", tag(lua, |n| Tag::Float(n as f32))?)?;
    nbt.set("double", tag(lua, Tag::Double)?)?;
    nbt.set("string", lua.create_function(|_, s: String| Ok(NbtValue(Tag::String(s))))?)?;
    nbt.set("byte_array", lua.create_function(|_, t: Table| Ok(NbtValue(Tag::ByteArray(numbers(t, |n| n as i64 as i8)?))))?)?;
    nbt.set("int_array", lua.create_function(|_, t: Table| Ok(NbtValue(Tag::IntArray(numbers(t, |n| n as i32)?))))?)?;
    nbt.set("long_array", lua.create_function(|_, t: Table| Ok(NbtValue(Tag::LongArray(numbers(t, |n| n as i64)?))))?)?;
    nbt.set("list", lua.create_function(|_, t: Table| Ok(NbtValue(Tag::List(t.sequence_values::<Value>().map(|v| v.and_then(to_tag)).collect::<mlua::Result<_>>()?))))?)?;
    nbt.set("compound", lua.create_function(|_, t: Table| Ok(NbtValue(compound(t)?)))?)?;
    g.set("nbt", nbt)?;
    let who = name.to_owned();
    g.set(
        "print",
        lua.create_function(move |_, args: mlua::MultiValue| {
            let line: Vec<String> = args.iter().map(|v| v.to_string().unwrap_or_else(|_| v.type_name().into())).collect();
            log::info!("{who}: {}", line.join("\t"));
            Ok(())
        })?,
    )?;
    Ok(())
}

struct ExportHook {
    ext: Extension,
    /// Which Luau states of a thread are this hook's.
    key: u64,
    round_water_up: bool,
}

thread_local! {
    static STATES: RefCell<HashMap<u64, Lua>> = RefCell::new(HashMap::new());
}

impl ChunkHook for ExportHook {
    fn name(&self) -> &str {
        &self.ext.name
    }

    fn round_water_up(&self) -> bool {
        self.round_water_up
    }

    fn chunk(&self, view: &ChunkView) -> Result<Vec<(String, Tag)>, String> {
        let lua = STATES.with(|s| -> Result<Lua, String> {
            if let Some(l) = s.borrow().get(&self.key) {
                return Ok(l.clone());
            }
            let l = start(&self.ext)?;
            s.borrow_mut().insert(self.key, l.clone());
            Ok(l)
        })?;
        if let Some(d) = lua.app_data_ref::<Arc<std::sync::Mutex<Instant>>>() {
            *d.lock().unwrap() = Instant::now() + CALL_BUDGET;
        }
        let hook: Function = lua.named_registry_value(HOOK_KEY).map_err(|e| e.to_string())?;
        let out = RefCell::new(Vec::new());
        lua.scope(|scope| {
            let chunk = lua.create_table()?;
            chunk.set("x", view.chunk_x)?;
            chunk.set("z", view.chunk_z)?;
            chunk.set("min_y", view.min_y)?;
            chunk.set("max_y", view.max_y)?;
            chunk.set("block", scope.create_function(|lua, (_, x, y, z): (Value, i32, i32, i32)| {
                let (name, props) = view.block(x, y, z);
                let t = lua.create_table()?;
                for (k, v) in props {
                    t.set(k.as_str(), v.as_str())?;
                }
                Ok((name.to_owned(), t))
            })?)?;
            chunk.set("still_water", scope.create_function(|_, (_, x, y, z): (Value, i32, i32, i32)| Ok(view.still_water(x, y, z)))?)?;
            chunk.set("water", scope.create_function(|_, (_, x, z): (Value, i32, i32)| Ok(match view.water(x, z) {
                Some(w) => (Some(w.top), Some(w.eighths)),
                None => (None, None),
            }))?)?;
            chunk.set("partial_water", scope.create_function(|lua, _: Value| {
                let list = lua.create_table()?;
                for z in 0..16 {
                    for x in 0..16 {
                        if let Some(w) = view.water(x, z).filter(|w| w.eighths > 0) {
                            let c = lua.create_table()?;
                            c.set("x", x)?;
                            c.set("z", z)?;
                            c.set("top", w.top)?;
                            c.set("eighths", w.eighths)?;
                            list.push(c)?;
                        }
                    }
                }
                Ok(list)
            })?)?;
            chunk.set("put", scope.create_function(|_, (_, name, v): (Value, String, Value)| {
                out.borrow_mut().push((name, to_tag(v)?));
                Ok(())
            })?)?;
            hook.call::<()>(chunk)
        })
        .map_err(|e| e.to_string())?;
        Ok(out.into_inner())
    }
}
