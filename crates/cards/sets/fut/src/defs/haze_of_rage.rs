use crate::helpers::*;
use crate::ids::HAZE_OF_RAGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Haze of Rage: Buyback {2} (You may pay an additional {2} as you cast this spell. If you do, put this card into your hand as it resolves.)
// Creatures you control get +1/+0 until end of turn.
// Storm (When you cast this spell, copy it for each spell cast before it this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HAZE_OF_RAGE, "Haze of Rage", "{1}{R}")
        .with_ability(Ability::buyback("{2}"))
        .spell(
            vec![],
            Effect::Pump {
                what: Objects::Matching(creatures_you_control()),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(0),
            },
        )
        .with_ability(Ability::storm())
}
