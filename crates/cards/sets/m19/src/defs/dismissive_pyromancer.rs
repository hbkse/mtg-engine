use crate::helpers::*;
use crate::ids::DISMISSIVE_PYROMANCER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Dismissive Pyromancer: {R}, {T}, Discard a card: Draw a card.
// {2}{R}, {T}, Sacrifice this creature: It deals 4 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DISMISSIVE_PYROMANCER,
        "Dismissive Pyromancer",
        "{1}{R}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}"), Cost::Tap, Cost::DiscardCard],
            vec![],
            Effect::draw(1),
        )
        .with_text("{R}, {T}, Discard a card: Draw a card."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{R}"), Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::creature()],
            Effect::damage(4, 0),
        )
        .with_text("{2}{R}, {T}, Sacrifice this creature: It deals 4 damage to target creature."),
    )
}
