use crate::helpers::*;
use crate::ids::BARRELS_OF_BLASTING_JELLY;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::target::TargetSpec;

// Barrels of Blasting Jelly: {1}: Add one mana of any color. Activate only once each turn.
// {5}, {T}, Sacrifice this artifact: It deals 5 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(
        BARRELS_OF_BLASTING_JELLY,
        "Barrels of Blasting Jelly",
        "{1}",
    )
    .with_ability(Ability::Activated(ActivatedAbility {
        // Rule 605.1a: no target, and it could add mana.
        mana_ability: true,
        // Rule 602.5b.
        once_per_turn: true,
        ..ActivatedAbility::new(
            vec![mana("{1}")],
            vec![],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            }),
        )
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{5}"), Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::creature()],
            Effect::damage(5, 0),
        )
        .with_text("{5}, {T}, Sacrifice this artifact: It deals 5 damage to target creature."),
    )
}
