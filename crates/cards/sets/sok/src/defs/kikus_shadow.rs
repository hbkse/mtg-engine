use crate::ids::KIKUS_SHADOW;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::Quantity;
use mtg_engine_core::target::TargetSpec;

// Kiku's Shadow: Target creature deals damage to itself equal to its power.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(KIKUS_SHADOW, "Kiku's Shadow", "{B}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::DealDamage {
            from: Objects::Target(0),
            to: DamageTo::Itself,
            amount: Amount::Quantity {
                of: Objects::Target(0),
                what: Quantity::Power,
            },
        },
    )
}
