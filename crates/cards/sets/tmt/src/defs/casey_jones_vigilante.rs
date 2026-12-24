use crate::ids::CASEY_JONES_VIGILANTE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::state::DelayedAt;

// Casey Jones, Vigilante: When Casey Jones enters, draw three cards. At the beginning of your next upkeep, discard three cards at random.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CASEY_JONES_VIGILANTE,
        "Casey Jones, Vigilante",
        "{1}{R}{R}",
        &["Human", "Berserker"],
        4,
        3,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::draw(3),
            // Rule 603.7: a delayed trigger at your next upkeep (not
            // `NextUpkeep`, which is the next turn's, whoever's it is).
            Effect::delayed(
                DelayedAt::NextTime(Box::new(Trigger::your_upkeep())),
                Effect::DiscardAtRandom {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(3),
                },
            ),
        ]))
        .with_text("When Casey Jones enters, draw three cards. At the beginning of your next upkeep, discard three cards at random."),
    )
}
