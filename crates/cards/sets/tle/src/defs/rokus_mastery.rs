use crate::ids::ROKUS_MASTERY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Roku's Mastery: Roku's Mastery deals X damage to target creature. If X is 4 or more, scry 2. (Look at the top two cards of your library, then put any number of them on the bottom and the rest on top in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(ROKUS_MASTERY, "Roku's Mastery", "{X}{R}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::X,
            },
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::X,
                    n: 4,
                },
                Effect::scry(2),
            ),
        ]),
    )
}
