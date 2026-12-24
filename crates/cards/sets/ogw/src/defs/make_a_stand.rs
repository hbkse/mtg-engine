use crate::helpers::*;
use crate::ids::MAKE_A_STAND;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Make a Stand: Creatures you control get +1/+0 and gain indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MAKE_A_STAND, "Make a Stand", "{2}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Pump {
                what: Objects::Matching(creatures_you_control()),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(0),
            },
            Effect::gain_keyword(Objects::Matching(creatures_you_control()), Indestructible),
        ]),
    )
}
