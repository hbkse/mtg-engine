use crate::helpers::*;
use crate::ids::OVERRUN;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Overrun: Creatures you control get +3/+3 and gain trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(OVERRUN, "Overrun", "{2}{G}{G}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Pump {
                what: Objects::Matching(creatures_you_control()),
                power: Amount::Fixed(3),
                toughness: Amount::Fixed(3),
            },
            Effect::gain_keyword(Objects::Matching(creatures_you_control()), Trample),
        ]),
    )
}
