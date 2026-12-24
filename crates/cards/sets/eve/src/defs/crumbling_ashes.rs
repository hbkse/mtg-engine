use crate::ids::CRUMBLING_ASHES;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Crumbling Ashes: At the beginning of your upkeep, destroy target creature with a -1/-1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CRUMBLING_ASHES, "Crumbling Ashes", "{1}{B}").with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![TargetSpec::object(
                ObjectFilter::creature().with_counter(CounterKind::MinusOneMinusOne),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text(
            "At the beginning of your upkeep, destroy target creature with a -1/-1 counter on it.",
        ),
    )
}
