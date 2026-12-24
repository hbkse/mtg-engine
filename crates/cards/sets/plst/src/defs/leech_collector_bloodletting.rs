use crate::ids::LEECH_COLLECTOR_BLOODLETTING;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};

// Leech Collector: Whenever you gain life for the first time each turn, this creature becomes prepared. (While it's prepared, you may cast a copy of its spell. Doing so unprepares it.)
// // Bloodletting: Each opponent loses 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEECH_COLLECTOR_BLOODLETTING,
        "Leech Collector",
        "{1}{B}",
        &["Human", "Warlock"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, true),
            vec![],
            Effect::BecomePrepared(Objects::This),
        )
        .with_text(
            "Whenever you gain life for the first time each turn, this creature becomes prepared.",
        ),
    )
    .with_prepare_spell(
        CardDefinition::sorcery(LEECH_COLLECTOR_BLOODLETTING, "Bloodletting", "{B}").spell(
            vec![],
            Effect::LoseLife {
                player: PlayerRef::EachOpponent,
                amount: Amount::Fixed(2),
            },
        ),
    )
}
