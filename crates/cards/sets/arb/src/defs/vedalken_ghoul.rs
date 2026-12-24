use crate::helpers::*;
use crate::ids::VEDALKEN_GHOUL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Vedalken Ghoul: Whenever this creature becomes blocked, defending player loses 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VEDALKEN_GHOUL,
        "Vedalken Ghoul",
        "{U}{B}",
        &["Vedalken", "Zombie"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            // Rule 509.3c: once, however many creatures block it.
            Trigger::BecomesBlocked {
                what: ObjectFilter::attached_self(),
                each_creature: false,
                by: None,
            },
            vec![],
            lose(4, PlayerRef::DefendingPlayer),
        )
        .with_text("Whenever this creature becomes blocked, defending player loses 4 life."),
    )
}
