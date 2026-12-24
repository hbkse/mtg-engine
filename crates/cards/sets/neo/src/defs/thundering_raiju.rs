use crate::helpers::*;
use crate::ids::THUNDERING_RAIJU;
use mtg_engine_core::ability::{Ability, Keyword::Haste, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Thundering Raiju: Haste
// Whenever this creature attacks, put a +1/+1 counter on target creature you control. Then this creature deals X damage to each opponent, where X is the number of modified creatures you control other than this creature. (Equipment, Auras you control, and counters are modifications.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THUNDERING_RAIJU,
        "Thundering Raiju",
        "{2}{R}{R}",
        &["Spirit"],
        3,
        3,
    )
    .with_keywords(&[Haste])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::creature().you_control()],
            Effect::seq(vec![
                plus_one_counter(Objects::Target(0)),
                // Rule 700.9: modified, counted after the counter is placed.
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::EachOpponent),
                    amount: count(creatures_you_control().modified(true).other()),
                },
            ]),
        )
        .with_text("Whenever this creature attacks, put a +1/+1 counter on target creature you control. Then this creature deals X damage to each opponent, where X is the number of modified creatures you control other than this creature."),
    )
}
