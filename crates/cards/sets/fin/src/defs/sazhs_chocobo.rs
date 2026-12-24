use crate::helpers::*;
use crate::ids::SAZHS_CHOCOBO;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;

// Sazh's Chocobo: Landfall — Whenever a land you control enters, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SAZHS_CHOCOBO, "Sazh's Chocobo", "{G}", &["Bird"], 0, 1).with_ability(
        Ability::triggered(
            landfall(),
            vec![],
            put_counters(Objects::This, CounterKind::PlusOnePlusOne, 1),
        )
        .with_text(
            "Landfall — Whenever a land you control enters, put a +1/+1 counter on this creature.",
        ),
    )
}
