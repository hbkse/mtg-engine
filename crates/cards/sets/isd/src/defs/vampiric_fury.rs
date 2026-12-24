use crate::ids::VAMPIRIC_FURY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Vampiric Fury: Vampire creatures you control get +2/+0 and gain first strike until end of turn. (They deal combat damage before creatures without first strike.)
pub fn card() -> CardDefinition {
    let vampires = || ObjectFilter::creature().you_control().subtype("Vampire");
    CardDefinition::instant(VAMPIRIC_FURY, "Vampiric Fury", "{1}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Pump {
                what: Objects::Matching(vampires()),
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(0),
            },
            Effect::gain_keyword(Objects::Matching(vampires()), Keyword::FirstStrike),
        ]),
    )
}
