use crate::helpers::*;
use crate::ids::IN_OKETRAS_NAME;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// In Oketra's Name: Zombies you control get +2/+1 until end of turn. Other creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(IN_OKETRAS_NAME, "In Oketra's Name", "{1}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::permanent().subtype("Zombie").you_control()),
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(1),
            },
            Effect::Pump {
                what: Objects::Matching(creatures_you_control().not_subtype("Zombie")),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            },
        ]),
    )
}
