use crate::ids::MURDOCKS_CRUSADE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Murdock's Crusade: Teamwork 4 (As an additional cost to cast this spell, you may tap any number of creatures you control with total power 4 or more.)
// Choose one. If this spell was cast using teamwork, choose both instead.
// • Street Justice — Exile target creature with toughness 4 or greater.
// • Legal Justice — Exile target enchantment with mana value 4 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MURDOCKS_CRUSADE, "Murdock's Crusade", "{1}{W}")
        .with_ability(Ability::teamwork(4))
        .modal(vec![
            (
                vec![TargetSpec::object(
                    ObjectFilter::creature().min_toughness(4),
                )],
                Effect::exile(Objects::Target(0)),
            ),
            (
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .with_type(mtg_engine_core::card::CardType::Enchantment)
                        .min_mana_value(4),
                )],
                Effect::exile(Objects::Target(0)),
            ),
        ])
        .choosing_with_teamwork(2)
}
