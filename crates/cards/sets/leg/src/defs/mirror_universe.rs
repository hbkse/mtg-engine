use crate::ids::MIRROR_UNIVERSE;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Mirror Universe: {T}, Sacrifice this artifact: Exchange life totals with target opponent. Activate only during your upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MIRROR_UNIVERSE, "Mirror Universe", "{6}").with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::All(vec![
                Condition::YourTurn,
                Condition::DuringStep(Step::Upkeep),
            ])),
            ..ActivatedAbility::new(
                vec![Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::opponent()],
                Effect::ExchangeLifeTotals {
                    a: PlayerRef::Controller,
                    b: PlayerRef::Target(0),
                },
            )
        })
        .with_text("{T}, Sacrifice this artifact: Exchange life totals with target opponent. Activate only during your upkeep."),
    )
}
