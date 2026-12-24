use crate::ids::ANGELIC_EDICT;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Angelic Edict: Exile target creature or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ANGELIC_EDICT, "Angelic Edict", "{4}{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().any_type(&[Creature, Enchantment]),
        )],
        Effect::exile(Objects::Target(0)),
    )
}
