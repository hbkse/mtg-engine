use crate::helpers::*;
use crate::ids::DEVOURING_TENDRILS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::TargetSpec;

// Devouring Tendrils: Target creature you control deals damage equal to its power to target creature or planeswalker you don't control. When the permanent you don't control dies this turn, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DEVOURING_TENDRILS, "Devouring Tendrils", "{1}{G}").spell(
        vec![
            TargetSpec::object(creatures_you_control()),
            TargetSpec::object(creature_or_planeswalker().opponent_controls()).separate_word(),
        ],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::Target(0),
                to: DamageTo::Target(1),
                amount: Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::Power,
                },
            },
            Effect::delayed(
                DelayedAt::LeavesBattlefield {
                    target: Objects::Target(1),
                    to_graveyard: true,
                    to_exile: false,
                    elsewhere: false,
                },
                Effect::gain_life(2),
            )
            .this_turn(),
        ]),
    )
}
