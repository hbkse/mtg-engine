use crate::ids::AURA_BARBS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Aura Barbs: Each enchantment deals 2 damage to its controller, then each Aura attached to a creature deals 2 damage to the creature it's attached to.
pub fn card() -> CardDefinition {
    let enchantments = || ObjectFilter::permanent().with_type(CardType::Enchantment);
    CardDefinition::instant(AURA_BARBS, "Aura Barbs", "{2}{R}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::DealDamage {
                    from: Objects::Matching(enchantments()),
                    to: DamageTo::ItsController,
                    amount: Amount::Fixed(2),
                },
                Effect::DealDamage {
                    from: Objects::Matching(
                        enchantments()
                            .subtype("Aura")
                            .attached_to(ObjectFilter::creature()),
                    ),
                    to: DamageTo::WhatItsAttachedTo,
                    amount: Amount::Fixed(2),
                },
            ]),
        )
}
