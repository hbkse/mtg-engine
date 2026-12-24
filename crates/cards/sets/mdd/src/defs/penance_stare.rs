use crate::helpers::*;
use crate::ids::PENANCE_STARE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Penance Stare: Destroy target attacking creature with mana value 3 or less.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PENANCE_STARE, "Penance Stare", "{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().attacking().max_mana_value(3),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
