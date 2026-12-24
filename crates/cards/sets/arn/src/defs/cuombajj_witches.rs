use crate::ids::CUOMBAJJ_WITCHES;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Cuombajj Witches: {T}: This creature deals 1 damage to any target and 1 damage to any target of an opponent's choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CUOMBAJJ_WITCHES,
        "Cuombajj Witches",
        "{B}{B}",
        &["Human", "Wizard"],
        1,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![
                TargetSpec::any_target(),
                TargetSpec::any_target()
                    .of_an_opponents_choice()
                    .separate_word(),
            ],
            Effect::damage_at_once(
                Objects::This,
                vec![
                    (DamageTo::Target(0), Amount::Fixed(1)),
                    (DamageTo::Target(1), Amount::Fixed(1)),
                ],
            ),
        )
        .with_text("{T}: This creature deals 1 damage to any target and 1 damage to any target of an opponent's choice."),
    )
}
