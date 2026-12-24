use crate::helpers::*;
use crate::ids::LAQUATUSS_CHAMPION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Laquatus's Champion: When this creature enters, target player loses 6 life.
// When this creature leaves the battlefield, that player gains 6 life.
// {B}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LAQUATUSS_CHAMPION,
        "Laquatus's Champion",
        "{4}{B}{B}",
        &["Nightmare", "Horror"],
        6,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::player()],
            lose(6, PlayerRef::Target(0)),
        )
        .with_text("When this creature enters, target player loses 6 life."),
    )
    // Rule 607.2: "that player" is the target of the ability above, resolved
    // or not.
    .with_ability(
        Ability::triggered(
            Trigger::this_leaves(),
            vec![],
            Effect::GainLife {
                player: PlayerRef::LastTargeted,
                amount: Amount::Fixed(6),
            },
        )
        .with_text("When this creature leaves the battlefield, that player gains 6 life."),
    )
    .with_ability(
        Ability::activated(vec![mana("{B}")], vec![], Effect::regenerate(Objects::This))
            .with_text("{B}: Regenerate this creature."),
    )
}
