//! Roles (rule 303.7): Aura enchantments with the subtype Role. The Role
//! tokens (111.10j-r: Cursed, Monster, Royal, Sorcerer, Virtuous, Wicked,
//! Young Hero) are colorless Aura Role enchantment tokens with enchant
//! creature; each is in the token store, built on [`CardDefinition::role_token`].
//!
//! "Create a [Role] token attached to [object]" is token creation with the
//! object it enters attached to (`Effect::create_tokens(..).attached_to(on)`,
//! rules 303.4f / 303.4i: the effect names what it enchants, and a token
//! that can't legally enchant it isn't created). The one rule of their own
//! is a state-based action, 303.7a / 704.5z: if a permanent has more than
//! one Role controlled by the same player attached to it, each of those
//! except the one with the most recent timestamp is put into its owner's
//! graveyard ([`redundant_roles`], called from `sba::check`). Roles other
//! players control on the same permanent stay.

use crate::card::{CardDefinition, CardType};
use crate::ids::{ObjectId, PlayerId};
use crate::state::GameState;
use crate::target::ObjectFilter;
use std::collections::BTreeMap;

/// Rule 303.7: the subtype.
const ROLE: &str = "Role";

impl CardDefinition {
    /// Rules 111.10j-r: a colorless Aura Role enchantment token named
    /// `name` with enchant creature (its other abilities added with
    /// `with_ability`).
    pub fn role_token(name: &str) -> CardDefinition {
        let mut token = CardDefinition::artifact_token(name, &["Aura", ROLE]);
        token.types = vec![CardType::Enchantment];
        token
            .abilities
            .push(crate::ability::Ability::Enchant(ObjectFilter::creature()));
        token
    }
}

/// Rules 303.7a / 704.5z: the Roles that go to their owners' graveyards:
/// of the Roles one player controls attached to the same permanent, every
/// one but the one with the most recent timestamp.
pub(crate) fn redundant_roles(s: &GameState) -> Vec<ObjectId> {
    let mut roles: BTreeMap<(ObjectId, PlayerId), Vec<(u64, ObjectId)>> = BTreeMap::new();
    for obj in s.permanents() {
        if let Some(host) = obj.attached_to
            && s.characteristics_arc(obj.id)
                .is_some_and(|c| c.subtypes.iter().any(|t| t == ROLE))
        {
            roles
                .entry((host, obj.controller))
                .or_default()
                .push((obj.timestamp, obj.id));
        }
    }
    let mut out = vec![];
    for (_, mut group) in roles {
        group.sort();
        group.pop();
        out.extend(group.into_iter().map(|(_, id)| id));
    }
    out
}
