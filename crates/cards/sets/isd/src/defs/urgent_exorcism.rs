use crate::ids::URGENT_EXORCISM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Urgent Exorcism: Destroy target Spirit or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::instant(URGENT_EXORCISM, "Urgent Exorcism", "{1}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent().any_of(vec![
            ObjectFilter::permanent().subtype("Spirit"),
            ObjectFilter::permanent().with_type(CardType::Enchantment),
        ]))],
        Effect::Destroy(Objects::Target(0)),
    )
}
