use crate::ids::ATRAXAS_FALL;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Atraxa's Fall: Destroy target artifact, battle, enchantment, or creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ATRAXAS_FALL, "Atraxa's Fall", "{1}{G}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent().any_of(vec![
            ObjectFilter::permanent().any_type(&[
                CardType::Artifact,
                CardType::Battle,
                CardType::Enchantment,
            ]),
            ObjectFilter::creature().with_keyword(Flying),
        ]))],
        Effect::Destroy(Objects::Target(0)),
    )
}
