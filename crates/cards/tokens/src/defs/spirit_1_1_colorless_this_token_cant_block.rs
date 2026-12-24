use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

/// "A 1/1 colorless Spirit creature token with \"This token can't block or
/// be blocked by non-Spirit creatures.\""
pub fn token() -> CardDefinition {
    let non_spirit = || ObjectFilter::creature().not_subtype("Spirit");
    creature("Spirit", &[], &["Spirit"], 1, 1)
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBlockCreatures(non_spirit()),
        }))
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlockedBy(non_spirit()),
        }))
}
