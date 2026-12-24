use crate::ids::DENY_THE_DIVINE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Deny the Divine: Counter target creature or enchantment spell. If that spell is countered this way, exile it instead of putting it into its owner's graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DENY_THE_DIVINE, "Deny the Divine", "{2}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::spell().any_type(&[CardType::Creature, CardType::Enchantment]),
        )],
        Effect::Counter {
            target: Objects::Target(0),
            exile_instead: Some(ObjectFilter::spell()),
        },
    )
}
