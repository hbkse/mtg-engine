use crate::helpers::*;
use crate::ids::HAUNTER_OF_NIGHTVEIL;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;

// Haunter of Nightveil: Creatures your opponents control get -1/-0.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAUNTER_OF_NIGHTVEIL,
        "Haunter of Nightveil",
        "{3}{U}{B}",
        &["Spirit"],
        3,
        4,
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: opponents_creatures(),
        power: Amount::Fixed(-1),
        toughness: Amount::Fixed(0),
    }))
}
