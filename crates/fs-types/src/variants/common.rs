//! The shared sets: one object per name, found by name.
//!
//! Pattern: Flyweight (registry) – the ONE shared object of a name; everyone else holds a [`Ref`].

use std::any::{Any, TypeId};
use std::collections::BTreeMap;
use std::marker::PhantomData;
use std::sync::Arc;

use super::{ObjectName, Shown, Surroundings, Variants};

/// How many near names an unknown name is answered with.
pub const NEAREST_MAX: usize = 3;

/// Pattern: Value Object – a reference to a shared object of the kind `K`: its name, never a copy.
#[derive(Debug)]
pub struct Ref<K: Variants> {
    name: ObjectName,
    kind: PhantomData<fn() -> K>,
}

impl<K: Variants> Clone for Ref<K> {
    fn clone(&self) -> Self {
        Self::new(self.name.clone())
    }
}

impl<K: Variants> PartialEq for Ref<K> {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}

impl<K: Variants> Eq for Ref<K> {}

impl<K: Variants> Ref<K> {
    /// The reference to the object of this name.
    #[must_use]
    pub fn new(name: ObjectName) -> Self {
        Self {
            name,
            kind: PhantomData,
        }
    }

    /// The name referred to.
    #[must_use]
    pub fn name(&self) -> &ObjectName {
        &self.name
    }
}

impl<K: Variants + 'static> Ref<K> {
    /// The object in the shared sets of these surroundings.
    #[must_use]
    pub fn find(&self, around: &Surroundings) -> Lookup<K> {
        match around.common().of::<K>() {
            Some(set) => set.find(&self.name),
            None => Lookup::Unknown {
                name: self.name.clone(),
                nearest: Vec::new(),
            },
        }
    }
}

/// What a lookup by name answers: never silently nothing, never a crash.
#[derive(Debug)]
pub enum Lookup<K> {
    /// The one object of that name.
    Found(Arc<K>),
    /// The name is not there.
    Unknown {
        /// The name asked for.
        name: ObjectName,
        /// At most [`NEAREST_MAX`] names that exist and are close, same namespace first.
        nearest: Vec<ObjectName>,
    },
}

impl<K: Variants> Lookup<K> {
    /// The object's answer; an unknown name is [`Used::Missing`](super::Used::Missing).
    #[must_use]
    pub fn show(&self, around: &Surroundings) -> Shown<&K::Value, K::On> {
        match self {
            Self::Found(object) => object.show(around),
            Self::Unknown { .. } => Shown::missing(),
        }
    }
}

/// Pattern: Value Object – the name is taken already: a shared thing exists once.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AlreadyNamed(pub ObjectName);

impl std::fmt::Display for AlreadyNamed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "name.taken {}", self.0)
    }
}

impl std::error::Error for AlreadyNamed {}

/// Pattern: Flyweight (registry) – the shared set of one kind, one object per name.
#[derive(Debug)]
pub struct CommonSet<K: Variants>(BTreeMap<ObjectName, Arc<K>>);

impl<K: Variants> Default for CommonSet<K> {
    fn default() -> Self {
        Self(BTreeMap::new())
    }
}

impl<K: Variants> CommonSet<K> {
    /// Takes the object under its own name.
    ///
    /// # Errors
    /// The name is taken; the set is unchanged.
    pub fn add(&mut self, object: K) -> Result<Ref<K>, AlreadyNamed> {
        let name = object.name().clone();
        if self.0.contains_key(&name) {
            return Err(AlreadyNamed(name));
        }
        self.0.insert(name.clone(), Arc::new(object));
        Ok(Ref::new(name))
    }

    /// The object of `name`, or what is close to it.
    #[must_use]
    pub fn find(&self, name: &ObjectName) -> Lookup<K> {
        if let Some(object) = self.0.get(name) {
            return Lookup::Found(Arc::clone(object));
        }
        let space = name.namespace();
        let mut close: Vec<&ObjectName> = self.0.keys().collect();
        close.sort_by_cached_key(|other| {
            (
                other.namespace() != space,
                strsim::levenshtein(name.as_str(), other.as_str()),
            )
        });
        Lookup::Unknown {
            name: name.clone(),
            nearest: close.into_iter().take(NEAREST_MAX).cloned().collect(),
        }
    }
}

/// Pattern: Registry – the shared sets of all kinds, one per kind. This crate does not know the kinds.
#[derive(Clone, Default)]
pub struct CommonSets(BTreeMap<TypeId, Arc<dyn Any + Send + Sync>>);

impl CommonSets {
    /// With the set of the kind `K`; a second set of the same kind replaces the first.
    #[must_use]
    pub fn with<K: Variants + 'static>(mut self, set: CommonSet<K>) -> Self {
        self.0.insert(TypeId::of::<K>(), Arc::new(set));
        self
    }

    /// The set of the kind `K`.
    #[must_use]
    pub fn of<K: Variants + 'static>(&self) -> Option<&CommonSet<K>> {
        self.0.get(&TypeId::of::<K>())?.downcast_ref()
    }
}

impl std::fmt::Debug for CommonSets {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "CommonSets({} kinds)", self.0.len())
    }
}
