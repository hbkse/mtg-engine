use crate::helpers::*;
use crate::ids::KEEPER_OF_THE_LIGHT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Keeper of the Light: {W}, {T}: Choose target opponent who has more life than you do as you activate this ability. You gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KEEPER_OF_THE_LIGHT,
        "Keeper of the Light",
        "{W}{W}",
        &["Human", "Wizard"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}"), Cost::Tap],
            vec![TargetSpec::opponent_who_as_chosen(
                Condition::AmountAtLeast {
                    amount: Amount::Minus(
                        Box::new(Amount::LifeOf(PlayerRef::ThatPlayer)),
                        Box::new(Amount::LifeOf(PlayerRef::Controller)),
                    ),
                    n: 1,
                },
            )],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(3),
            },
        )
        .with_text("{W}, {T}: Choose target opponent who has more life than you do as you activate this ability. You gain 3 life."),
    )
}
