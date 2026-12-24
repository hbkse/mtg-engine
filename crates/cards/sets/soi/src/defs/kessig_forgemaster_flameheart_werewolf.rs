use crate::helpers::*;
use crate::ids::KESSIG_FORGEMASTER_FLAMEHEART_WEREWOLF;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, That};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Kessig Forgemaster: Whenever this creature blocks or becomes blocked by a creature, this creature deals 1 damage to that creature.
// At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
// // Flameheart Werewolf: Whenever this creature blocks or becomes blocked by a creature, this creature deals 2 damage to that creature.
// At the beginning of each upkeep, if a player cast two or more spells last turn, transform this creature.
fn block_damage(n: i32, text: &str) -> Ability {
    // Rule 603.7c.
    Ability::triggered(
        Trigger::AnyOf(vec![
            Trigger::Blocks {
                what: ObjectFilter::attached_self(),
                each_creature: true,
                blocked: Some(ObjectFilter::creature()),
            },
            Trigger::BecomesBlocked {
                what: ObjectFilter::attached_self(),
                each_creature: true,
                by: Some(ObjectFilter::creature()),
            },
        ]),
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::That(That::Triggering),
            amount: Amount::Fixed(n),
        },
    )
    .with_text(text)
}

pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KESSIG_FORGEMASTER_FLAMEHEART_WEREWOLF,
        "Kessig Forgemaster",
        "{1}{R}",
        &["Human", "Shaman", "Werewolf"],
        2,
        1,
    )
    .with_ability(block_damage(
        1,
        "Whenever this creature blocks or becomes blocked by a creature, this creature deals 1 damage to that creature.",
    ))
    .with_ability(werewolf_transform_front())
    .with_back_face(
        CardDefinition::creature(
            KESSIG_FORGEMASTER_FLAMEHEART_WEREWOLF,
            "Flameheart Werewolf",
            "",
            &["Werewolf"],
            3,
            2,
        )
        .with_color_indicator(&[Color::Red])
        .with_ability(block_damage(
            2,
            "Whenever this creature blocks or becomes blocked by a creature, this creature deals 2 damage to that creature.",
        ))
        .with_ability(werewolf_transform_back()),
    )
}
