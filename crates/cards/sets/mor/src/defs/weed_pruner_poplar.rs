use crate::ids::WEED_PRUNER_POPLAR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Weed-Pruner Poplar: At the beginning of your upkeep, target creature other than this creature gets -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WEED_PRUNER_POPLAR, "Weed-Pruner Poplar", "{4}{B}", &["Treefolk", "Assassin"], 3, 3)
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![TargetSpec::object(ObjectFilter::creature().other())],
                Effect::pump(0, -1, -1),
            )
            .with_text("At the beginning of your upkeep, target creature other than this creature gets -1/-1 until end of turn."),
        )
}
