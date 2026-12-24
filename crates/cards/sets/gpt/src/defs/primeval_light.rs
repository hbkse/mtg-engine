use crate::ids::PRIMEVAL_LIGHT;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Primeval Light: Destroy all enchantments target player controls.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PRIMEVAL_LIGHT, "Primeval Light", "{3}{G}").spell(
        vec![TargetSpec::player()],
        Effect::Destroy(Objects::Matching(
            ObjectFilter::permanent()
                .with_type(CardType::Enchantment)
                .controlled_by(ControllerFilter::TargetPlayer(0)),
        )),
    )
}
