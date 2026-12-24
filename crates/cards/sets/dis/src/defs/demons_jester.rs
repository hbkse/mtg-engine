use crate::helpers::*;
use crate::ids::DEMONS_JESTER;
use mtg_engine_core::ability::{Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Demon's Jester: Flying
// Hellbent — This creature gets +2/+1 as long as you have no cards in hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DEMONS_JESTER, "Demon's Jester", "{3}{B}", &["Imp"], 2, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(self_static(
            hellbent(),
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached_self(),
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(1),
            },
        ))
}
