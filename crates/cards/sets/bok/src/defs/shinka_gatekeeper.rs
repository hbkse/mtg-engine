use crate::ids::SHINKA_GATEKEEPER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Shinka Gatekeeper: Whenever this creature is dealt damage, it deals that much damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHINKA_GATEKEEPER,
        "Shinka Gatekeeper",
        "{2}{R}",
        &["Ogre", "Warrior"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached_self()),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::Controller),
                amount: Amount::EventAmount,
            },
        )
        .with_text("Whenever this creature is dealt damage, it deals that much damage to you."),
    )
}
