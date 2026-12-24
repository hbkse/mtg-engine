use crate::ids::SHIFTING_LOYALTIES;

use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Shifting Loyalties: Exchange control of two target permanents that share a card type. (Artifact, creature, enchantment, land, and planeswalker are card types.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SHIFTING_LOYALTIES, "Shifting Loyalties", "{5}{U}").spell(
        vec![
            // Rule 110.4.
            TargetSpec::object(ObjectFilter::permanent())
                .together(Together::Share(SharedQuality::PermanentType)),
            TargetSpec::object(ObjectFilter::permanent()),
        ],
        Effect::ExchangeControl {
            a: Objects::Target(0),
            b: Objects::Target(1),
        },
    )
}
