use crate::helpers::*;
use crate::ids::ATMOSPHERIC_GREENHOUSE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Atmospheric Greenhouse: When this Spacecraft enters, put a +1/+1 counter on each creature you control.
// Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 8+.)
// 8+ | Flying, trample
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ATMOSPHERIC_GREENHOUSE, "Atmospheric Greenhouse", "{4}{G}")
        .with_subtypes(&["Spacecraft"])
        .with_pt(5, 4)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                plus_one_counter_on(Objects::Matching(creatures_you_control())),
            )
            .with_text(
                "When this Spacecraft enters, put a +1/+1 counter on each creature you control.",
            ),
        )
        .with_ability(Ability::station())
        .station_symbol(
            8,
            vec![
                Ability::Keyword(Keyword::Flying),
                Ability::Keyword(Keyword::Trample),
            ],
            true,
        )
}
