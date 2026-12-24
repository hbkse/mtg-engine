use crate::ids::MAGUS_OF_THE_MIRROR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Magus of the Mirror: {T}, Sacrifice this creature: Exchange life totals with target opponent. Activate only during your upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAGUS_OF_THE_MIRROR,
        "Magus of the Mirror",
        "{4}{B}{B}",
        &["Human", "Wizard"],
        4,
        2,
    )
    .with_ability({
        let Ability::Activated(mut a) = Ability::activated(
            vec![Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::opponent()],
            Effect::ExchangeLifeTotals {
                a: PlayerRef::Controller,
                b: PlayerRef::Target(0),
            },
        ) else {
            unreachable!()
        };
        a.condition = Some(Condition::All(vec![
            Condition::YourTurn,
            Condition::DuringStep(mtg_engine_core::turn::Step::Upkeep),
        ]));
        Ability::Activated(a).with_text("{T}, Sacrifice this creature: Exchange life totals with target opponent. Activate only during your upkeep.")
    })
}
