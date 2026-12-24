use crate::helpers::*;
use crate::ids::TITANBONES_TOWERING_HEART;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Titanbones, Towering Heart: Reach
// Whenever you gain life, put two +1/+1 counters on Titanbones.
// When you discard this card, you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TITANBONES_TOWERING_HEART,
        "Titanbones, Towering Heart",
        "{3}{G}",
        &["Skeleton", "Druid"],
        4,
        3,
    )
    .legendary()
    .with_keywords(&[Reach])
    .with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![],
            plus_one(Objects::This, 2),
        )
        .with_text("Whenever you gain life, put two +1/+1 counters on Titanbones."),
    )
    .with_ability(
        Ability::triggered(Trigger::DiscardThis, vec![], Effect::gain_life(3))
            .with_text("When you discard this card, you gain 3 life."),
    )
}
