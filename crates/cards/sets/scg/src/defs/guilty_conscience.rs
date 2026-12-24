use crate::ids::GUILTY_CONSCIENCE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Guilty Conscience: Enchant creature
// Whenever enchanted creature deals damage, this Aura deals that much damage to that creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        GUILTY_CONSCIENCE,
        "Guilty Conscience",
        "{W}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(ObjectFilter::attached(), None, DamageRecipient::Anything),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::That(That::Triggering),
                amount: Amount::EventAmount,
            },
        )
        .with_text("Whenever enchanted creature deals damage, this Aura deals that much damage to that creature."),
    )
}
