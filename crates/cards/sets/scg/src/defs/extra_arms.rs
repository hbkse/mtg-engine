use crate::ids::EXTRA_ARMS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Extra Arms: Enchant creature
// Whenever enchanted creature attacks, it deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::aura(EXTRA_ARMS, "Extra Arms", "{4}{R}", ObjectFilter::creature()).with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached()),
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::Triggering,
                to: DamageTo::Target(0),
                amount: Amount::Fixed(2),
            },
        )
        .with_text("Whenever enchanted creature attacks, it deals 2 damage to any target."),
    )
}
