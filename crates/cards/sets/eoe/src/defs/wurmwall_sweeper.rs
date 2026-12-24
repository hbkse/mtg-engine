use crate::ids::WURMWALL_SWEEPER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Wurmwall Sweeper: When this Spacecraft enters, surveil 2.
// Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 4+.)
// 4+ | Flying
pub fn card() -> CardDefinition {
    CardDefinition::artifact(WURMWALL_SWEEPER, "Wurmwall Sweeper", "{2}")
        .with_subtypes(&["Spacecraft"])
        .with_pt(2, 2)
        .with_ability(
            Ability::when_enters(Effect::surveil(2))
                .with_text("When this Spacecraft enters, surveil 2."),
        )
        .with_ability(Ability::station())
        .station_symbol(4, vec![Ability::Keyword(Keyword::Flying)], true)
}
