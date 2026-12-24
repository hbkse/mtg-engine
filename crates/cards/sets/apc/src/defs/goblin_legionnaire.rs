use crate::helpers::*;
use crate::ids::GOBLIN_LEGIONNAIRE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::TargetSpec;

// Goblin Legionnaire: {R}, Sacrifice this creature: It deals 2 damage to any target.
// {W}, Sacrifice this creature: Prevent the next 2 damage that would be dealt to any target this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GOBLIN_LEGIONNAIRE, "Goblin Legionnaire", "{R}{W}", &["Goblin", "Soldier"], 2, 2)
    .with_ability(
        Ability::activated(
            vec![mana("{R}"), Cost::SacrificeThis],
            vec![TargetSpec::any_target()],
            Effect::damage(2, 0),
        )
        .with_text("{R}, Sacrifice this creature: It deals 2 damage to any target."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}"), Cost::SacrificeThis],
            vec![TargetSpec::any_target()],
            Effect::prevent_next_damage_to_target(0, Amount::Fixed(2)),
        )
        .with_text("{W}, Sacrifice this creature: Prevent the next 2 damage that would be dealt to any target this turn."),
    )
}
