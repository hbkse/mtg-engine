use crate::ids::PHYREXIAN_VATMOTHER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Phyrexian Vatmother: Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in the form of poison counters.)
// At the beginning of your upkeep, you get a poison counter.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHYREXIAN_VATMOTHER,
        "Phyrexian Vatmother",
        "{2}{B}{B}",
        &["Phyrexian", "Horror"],
        4,
        5,
    )
    .with_keywords(&[Keyword::Infect])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::poison_counters(PlayerRef::Controller, 1),
        )
        .with_text("At the beginning of your upkeep, you get a poison counter."),
    )
}
