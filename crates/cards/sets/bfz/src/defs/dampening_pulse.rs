use crate::helpers::*;
use crate::ids::DAMPENING_PULSE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;

// Dampening Pulse: Creatures your opponents control get -1/-0.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DAMPENING_PULSE, "Dampening Pulse", "{3}{U}").with_ability(
        Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: opponents_creatures(),
            power: Amount::Fixed(-1),
            toughness: Amount::Fixed(0),
        }),
    )
}
