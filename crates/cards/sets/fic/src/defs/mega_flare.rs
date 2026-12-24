use crate::helpers::*;
use crate::ids::MEGA_FLARE;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Mega Flare: Kicker {3}{R}{R}
// If this spell was kicked, create a 6/6 red Dragon creature token with flying.
// For each opponent, choose up to one target creature that player controls. Mega Flare deals damage equal to the greatest power among creatures you control to each of the chosen creatures.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MEGA_FLARE, "Mega Flare", "{2}{R}")
        .with_ability(Ability::kicker("{3}{R}{R}"))
        .spell(
            vec![TargetSpec::creature().opponent_controls().optional()],
            Effect::seq(vec![
                Effect::when(
                    Condition::Kicked,
                    Effect::create_tokens(token("fic", token_ids::DRAGON_6_6_RED), 1),
                ),
                // The Dragon counts: it's already there.
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::EachTarget,
                    amount: Amount::Aggregate {
                        over: Objects::Matching(creatures_you_control()),
                        what: Aggregate::GreatestPower,
                    },
                },
            ]),
        )
}
