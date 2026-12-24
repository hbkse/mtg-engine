use crate::helpers::*;
use crate::ids::NECRA_DISCIPLE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce};
use mtg_engine_core::target::TargetSpec;

// Necra Disciple: {G}, {T}: Add one mana of any color.
// {W}, {T}: Prevent the next 1 damage that would be dealt to any target this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NECRA_DISCIPLE,
        "Necra Disciple",
        "{B}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .with_ability(mana_ability(
        vec![mana("{G}"), Cost::Tap],
        Effect::produce(ManaProduce::Choice {
            options: ANY_COLOR.to_vec(),
            count: 1,
        }),
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{W}"), Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::prevent_next_damage_to_target(0, Amount::Fixed(1)),
        )
        .with_text(
            "{W}, {T}: Prevent the next 1 damage that would be dealt to any target this turn.",
        ),
    )
}
