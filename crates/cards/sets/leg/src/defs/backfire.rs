use crate::ids::BACKFIRE;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Backfire: Enchant creature
// Whenever enchanted creature deals damage to you, this Aura deals that much damage to that creature's controller.
pub fn card() -> CardDefinition {
    CardDefinition::aura(BACKFIRE, "Backfire", "{U}", ObjectFilter::creature()).with_ability(
        // Its controller as it last existed (rule 608.2h).
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached(),
                None,
                DamageRecipient::Player(Who::You),
            ),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::ControllerOf(That::Triggering)),
                amount: Amount::EventAmount,
            },
        )
        .with_text("Whenever enchanted creature deals damage to you, this Aura deals that much damage to that creature's controller."),
    )
}
