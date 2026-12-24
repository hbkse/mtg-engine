use crate::ids::MORSKA_UNDERSEA_SLEUTH;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Morska, Undersea Sleuth: You have no maximum hand size.
// At the beginning of your upkeep, investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// Whenever you draw your second card each turn, put two +1/+1 counters on Morska.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MORSKA_UNDERSEA_SLEUTH,
        "Morska, Undersea Sleuth",
        "{G}{W}{U}",
        &["Vedalken", "Fish", "Detective"],
        2,
        3,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::NoMaximumHandSize))
    .with_ability(
        Ability::triggered(Trigger::your_upkeep(), vec![], Effect::investigate())
            .with_text("At the beginning of your upkeep, investigate."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, Some(2)),
            vec![],
            Effect::plus_one_counters_on_self(2),
        )
        .with_text(
            "Whenever you draw your second card each turn, put two +1/+1 counters on Morska.",
        ),
    )
}
