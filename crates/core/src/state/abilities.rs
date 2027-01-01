//! An object's abilities, as they are and as they were as it was cast.

use super::{ContinuousEffectKind, GameState};
use crate::ability::{Ability, Keyword};
use crate::card::CardDefinition;
use crate::ids::ObjectId;
use std::sync::Arc;

impl GameState {
    /// Abilities that resolved effects give objects (rules 611.2c, 611.2e,
    /// 611.2f).
    pub(crate) fn granted_abilities(&self) -> impl Iterator<Item = &Ability> + '_ {
        let effects = self.continuous_effects.iter().flat_map(|e| match &e.kind {
            ContinuousEffectKind::GainAbility(a) => std::slice::from_ref(&**a),
            ContinuousEffectKind::Characteristics(c) => c.add_abilities.as_slice(),
            ContinuousEffectKind::RulesText { abilities, .. } => abilities.as_slice(),
            _ => &[],
        });
        let entering = self
            .entering_with
            .iter()
            .flat_map(|(_, c)| c.add_abilities.iter());
        let next_spell = self.next_spell_effects.iter().map(|(_, _, a)| a);
        effects.chain(entering).chain(next_spell)
    }

    /// Whether the object currently has a keyword: printed (rule 113.3) or
    /// granted, and not removed (layer 6, rule 613.1f).
    pub fn has_keyword(&self, id: ObjectId, keyword: Keyword) -> bool {
        self.characteristics_arc(id)
            .is_some_and(|c| c.has_printed_keyword(keyword))
    }
}

/// An object's abilities as its current characteristics list them
/// (`GameState::ability_list`): shared with the layer system's memo, read
/// as a slice.
#[derive(Clone, Debug, Default)]
pub struct AbilityList(pub(super) Option<Arc<CardDefinition>>);

impl AbilityList {
    /// The abilities `card` lists.
    pub fn of(card: Arc<CardDefinition>) -> AbilityList {
        AbilityList(Some(card))
    }
}

impl std::ops::Deref for AbilityList {
    type Target = [Ability];
    fn deref(&self) -> &[Ability] {
        match &self.0 {
            Some(c) => &c.abilities[..],
            None => &[],
        }
    }
}

/// The abilities an object has as a player casts it
/// (`GameState::abilities_as_cast`), read as a slice.
#[derive(Clone, Debug)]
pub enum AbilitiesAsCast {
    /// Its own.
    Own(AbilityList),
    /// Those and the ones it's given.
    With(Vec<Ability>),
}

impl std::ops::Deref for AbilitiesAsCast {
    type Target = [Ability];
    fn deref(&self) -> &[Ability] {
        match self {
            AbilitiesAsCast::Own(list) => list,
            AbilitiesAsCast::With(all) => all,
        }
    }
}

impl<'a> IntoIterator for &'a AbilitiesAsCast {
    type Item = &'a Ability;
    type IntoIter = std::slice::Iter<'a, Ability>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<'a> IntoIterator for &'a AbilityList {
    type Item = &'a Ability;
    type IntoIter = std::slice::Iter<'a, Ability>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
