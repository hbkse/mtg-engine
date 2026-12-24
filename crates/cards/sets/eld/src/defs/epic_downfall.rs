use crate::ids::EPIC_DOWNFALL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Epic Downfall: Exile target creature with mana value 3 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EPIC_DOWNFALL, "Epic Downfall", "{1}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().min_mana_value(3),
        )],
        Effect::exile(Objects::Target(0)),
    )
}
