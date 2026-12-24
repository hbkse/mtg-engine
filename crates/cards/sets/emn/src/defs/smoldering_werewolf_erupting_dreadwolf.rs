use crate::helpers::*;
use crate::ids::SMOLDERING_WEREWOLF_ERUPTING_DREADWOLF;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Smoldering Werewolf: When this creature enters, it deals 1 damage to each of up to two target creatures.
// {4}{R}{R}: Transform this creature.
// // Erupting Dreadwolf: Whenever this creature attacks, it deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SMOLDERING_WEREWOLF_ERUPTING_DREADWOLF,
        "Smoldering Werewolf",
        "{2}{R}{R}",
        &["Werewolf", "Horror"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::EachTarget,
                amount: Amount::Fixed(1),
            },
        )
        .with_text(
            "When this creature enters, it deals 1 damage to each of up to two target creatures.",
        ),
    )
    .with_ability(transform_this_creature("{4}{R}{R}"))
    .with_back_face(
        CardDefinition::creature(
            SMOLDERING_WEREWOLF_ERUPTING_DREADWOLF,
            "Erupting Dreadwolf",
            "",
            &["Eldrazi", "Werewolf"],
            6,
            4,
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::any_target()],
                Effect::damage(2, 0),
            )
            .with_text("Whenever this creature attacks, it deals 2 damage to any target."),
        ),
    )
}
