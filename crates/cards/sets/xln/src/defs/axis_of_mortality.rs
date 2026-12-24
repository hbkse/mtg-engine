use crate::ids::AXIS_OF_MORTALITY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Axis of Mortality: At the beginning of your upkeep, you may have two target players exchange life totals.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(AXIS_OF_MORTALITY, "Axis of Mortality", "{4}{W}{W}").with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![
                TargetSpec::player(),
                TargetSpec::player().different_from_target(0),
            ],
            Effect::Optional {
                effect: Box::new(Effect::ExchangeLifeTotals {
                    a: PlayerRef::Target(0),
                    b: PlayerRef::Target(1),
                }),
            },
        )
        .with_text("At the beginning of your upkeep, you may have two target players exchange life totals."),
    )
}
