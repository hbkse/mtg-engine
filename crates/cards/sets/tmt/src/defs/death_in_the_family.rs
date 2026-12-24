use crate::ids::DEATH_IN_THE_FAMILY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Death in the Family: Exile target creature with mana value 3 or less.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DEATH_IN_THE_FAMILY, "Death in the Family", "{1}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().max_mana_value(3),
        )],
        Effect::exile(Objects::Target(0)),
    )
}
