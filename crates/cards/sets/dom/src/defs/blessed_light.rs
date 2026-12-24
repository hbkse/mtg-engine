use crate::ids::BLESSED_LIGHT;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Blessed Light: Exile target creature or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BLESSED_LIGHT, "Blessed Light", "{4}{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().with_type(CardType::Enchantment),
        )],
        Effect::exile(Objects::Target(0)),
    )
}
