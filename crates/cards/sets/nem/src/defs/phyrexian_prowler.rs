use crate::ids::PHYREXIAN_PROWLER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::object::CounterKind;

// Phyrexian Prowler: Fading 3 (This creature enters with three fade counters on it. At the beginning of your upkeep, remove a fade counter from it. If you can't, sacrifice it.)
// Remove a fade counter from this creature: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHYREXIAN_PROWLER,
        "Phyrexian Prowler",
        "{3}{B}",
        &["Phyrexian", "Zombie", "Mercenary"],
        3,
        3,
    )
    .fading(3)
    .with_ability(
        Ability::activated(
            vec![Cost::RemoveCounters {
                counter: CounterKind::fade(),
                count: 1,
            }],
            vec![],
            Effect::pump_self(1, 1),
        )
        .with_text(
            "Remove a fade counter from this creature: This creature gets +1/+1 until end of turn.",
        ),
    )
}
