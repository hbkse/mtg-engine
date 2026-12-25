//! The last known information of objects that left ([`Departed`], rules
//! 113.7a, 608.2h). What's kept is hardly ever asked about, so each look at
//! it is noted ([`crate::lookups`]):
//!
//! - [`get`](Departed::get), [`get_mut`](Departed::get_mut) and
//!   [`remove`](Departed::remove) note that it was looked at, if the caller
//!   doesn't take what's kept under that id into account
//!   ([`Watch::left_out`](lookups::Watch::left_out));
//! - [`iter`](Departed::iter) notes that everything was gone through.
//!
//! Whether anything is kept under an id
//! ([`contains_key`](Departed::contains_key), or finding nothing) isn't
//! noted.

use crate::ids::ObjectId;
use crate::lookups;
use crate::object::GameObject;
use crate::shared::Shared;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Objects as they last existed, by id.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(transparent)]
pub struct Departed(BTreeMap<ObjectId, Shared<GameObject>>);

impl Departed {
    pub fn get(&self, id: &ObjectId) -> Option<&Shared<GameObject>> {
        let was = self.0.get(id)?;
        lookups::note_as_it_left(*id);
        Some(was)
    }
    pub fn get_mut(&mut self, id: &ObjectId) -> Option<&mut Shared<GameObject>> {
        let was = self.0.get_mut(id)?;
        lookups::note_as_it_left(*id);
        Some(was)
    }
    pub fn contains_key(&self, id: &ObjectId) -> bool {
        self.0.contains_key(id)
    }
    pub fn insert(&mut self, id: ObjectId, was: Shared<GameObject>) {
        self.0.insert(id, was);
    }
    pub fn remove(&mut self, id: &ObjectId) -> Option<Shared<GameObject>> {
        let was = self.0.remove(id)?;
        lookups::note_as_it_left(*id);
        Some(was)
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    pub fn clear(&mut self) {
        self.0.clear();
    }
    /// Forgets all but those `keep` is true for.
    pub fn retain(&mut self, keep: impl Fn(&ObjectId) -> bool) {
        self.0.retain(|id, _| keep(id));
    }
    pub fn iter(&self) -> impl Iterator<Item = (&ObjectId, &Shared<GameObject>)> {
        lookups::note_departed();
        self.0.iter()
    }
    /// All of it, without noting it: only for what isn't an answer about
    /// the game (what tells positions apart, the cards there are to show).
    pub fn unnoted(&self) -> &BTreeMap<ObjectId, Shared<GameObject>> {
        &self.0
    }
    /// All of it to change, without noting it: only for a change made to
    /// each on its own, whatever else there is.
    pub fn unnoted_mut(&mut self) -> &mut BTreeMap<ObjectId, Shared<GameObject>> {
        &mut self.0
    }
}
