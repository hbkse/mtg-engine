use crate::helpers::*;
use crate::ids::INNER_SANCTUM;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, ResolutionCost};

// Inner Sanctum: Cumulative upkeep—Pay 2 life. (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// Prevent all damage that would be dealt to creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(INNER_SANCTUM, "Inner Sanctum", "{1}{W}{W}")
        .with_ability(Ability::cumulative_upkeep_with(
            ResolutionCost::Life {
                amount: Amount::Fixed(2),
            },
            "Cumulative upkeep—Pay 2 life.",
        ))
        .with_ability(Ability::Static(StaticAbility::Prevent {
            combat: None,
            to: Some(creatures_you_control()),
            to_player: None,
            from: None,
            amount: Default::default(),
            then: None,
        }))
}
