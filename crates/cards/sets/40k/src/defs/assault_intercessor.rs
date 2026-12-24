use crate::ids::ASSAULT_INTERCESSOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Assault Intercessor: First strike, menace
// Chainsword — Whenever a creature an opponent controls dies, that player loses 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ASSAULT_INTERCESSOR,
        "Assault Intercessor",
        "{1}{W}{B}",
        &["Astartes", "Warrior"],
        3,
        2,
    )
    .with_keywords(&[Keyword::FirstStrike, Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().opponent_controls()),
            vec![],
            Effect::LoseLife {
                player: PlayerRef::Triggering,
                amount: Amount::Fixed(2),
            },
        )
        .with_text(
            "Chainsword — Whenever a creature an opponent controls dies, that player loses 2 life.",
        ),
    )
}
