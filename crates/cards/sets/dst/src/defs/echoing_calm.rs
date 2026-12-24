use crate::helpers::*;
use crate::ids::ECHOING_CALM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Echoing Calm: Destroy target enchantment and all other enchantments with the same name as that enchantment.
pub fn card() -> CardDefinition {
    let enchantment = || ObjectFilter::permanent().with_type(CardType::Enchantment);
    CardDefinition::instant(ECHOING_CALM, "Echoing Calm", "{1}{W}").spell(
        vec![TargetSpec::object(enchantment())],
        Effect::Destroy(target_and_namesakes(enchantment())),
    )
}
