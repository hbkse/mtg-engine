use crate::ids::SUNWEB;
use mtg_engine_core::ability::{Ability, Keyword::*, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Sunweb: Defender (This creature can't attack.)
// Flying
// This creature can't block creatures with power 2 or less.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SUNWEB, "Sunweb", "{3}{W}", &["Wall"], 5, 6)
        .with_keywords(&[Defender, Flying])
        // Rule 509.1b: a restriction on blocking.
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBlockCreatures(ObjectFilter::creature().max_power(2)),
        }))
}
