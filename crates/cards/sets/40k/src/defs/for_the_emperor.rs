use crate::helpers::*;
use crate::ids::FOR_THE_EMPEROR;
use mtg_engine_core::ability::Keyword::{Lifelink, Vigilance};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// For the Emperor!: Creatures you control get +2/+2 and gain vigilance and lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FOR_THE_EMPEROR, "For the Emperor!", "{3}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Pump {
                what: Objects::Matching(creatures_you_control()),
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(2),
            },
            Effect::gain_keyword(Objects::Matching(creatures_you_control()), Vigilance),
            Effect::gain_keyword(Objects::Matching(creatures_you_control()), Lifelink),
        ]),
    )
}
