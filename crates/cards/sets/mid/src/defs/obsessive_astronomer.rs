use crate::ids::OBSESSIVE_ASTRONOMER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Obsessive Astronomer: If it's neither day nor night, it becomes day as this creature enters.
// Whenever day becomes night or night becomes day, discard up to two cards, then draw that many cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OBSESSIVE_ASTRONOMER,
        "Obsessive Astronomer",
        "{1}{R}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::AsEntersEffect {
        effect: Box::new(Effect::becomes_day_if_neither()),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::day_night_changes(),
            vec![],
            Effect::seq(vec![
                Effect::DiscardAnyNumber {
                    player: PlayerRef::Controller,
                    max: Some(Amount::Fixed(2)),
                }.named("discarded"),
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::named("discarded"),
                },
            ]),
        )
        .with_text("Whenever day becomes night or night becomes day, discard up to two cards, then draw that many cards."),
    )
}
