use crate::helpers::*;
use crate::ids::DEFILING_DAEMOGOTH;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Defiling Daemogoth: Menace
// Whenever a creature you control deals combat damage to a player, you gain 1 life.
// At the beginning of your end step, each opponent loses X life, where X is the amount of life you gained this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DEFILING_DAEMOGOTH, "Defiling Daemogoth", "{3}{B}{B}", &["Demon"], 5, 4)
        .with_keywords(&[Keyword::Menace])
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    creatures_you_control(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                vec![],
                Effect::gain_life(1),
            )
            .with_text("Whenever a creature you control deals combat damage to a player, you gain 1 life."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                Effect::LoseLife {
                    player: PlayerRef::EachOpponent,
                    amount: Amount::life_gained_this_turn(),
                },
            )
            .with_text("At the beginning of your end step, each opponent loses X life, where X is the amount of life you gained this turn."),
        )
}
