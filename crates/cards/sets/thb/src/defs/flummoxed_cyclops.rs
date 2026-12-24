use crate::ids::FLUMMOXED_CYCLOPS;
use mtg_engine_core::ability::{Ability, Keyword::Reach, Restriction, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Flummoxed Cyclops: Reach
// Whenever two or more creatures your opponents control attack, this creature can't block this combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLUMMOXED_CYCLOPS,
        "Flummoxed Cyclops",
        "{3}{R}",
        &["Cyclops"],
        4,
        4,
    )
    .with_keywords(&[Reach])
    .with_ability(
        Ability::triggered(
            Trigger::attack(Who::Opponent, 2),
            vec![],
            Effect::UntilEndOfCombat(Box::new(Effect::restrict(
                Objects::This,
                Restriction::CantBlock,
            ))),
        )
        .with_text("Whenever two or more creatures your opponents control attack, this creature can't block this combat."),
    )
}
