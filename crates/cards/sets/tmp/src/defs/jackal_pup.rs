use crate::ids::JACKAL_PUP;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Jackal Pup: Whenever this creature is dealt damage, it deals that much damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::creature(JACKAL_PUP, "Jackal Pup", "{R}", &["Jackal"], 2, 1).with_ability(
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached_self()),
            vec![],
            Effect::DealDamage {
                from: Objects::Triggering,
                to: DamageTo::Players(PlayerRef::Controller),
                amount: Amount::EventAmount,
            },
        )
        .with_text("Whenever this creature is dealt damage, it deals that much damage to you."),
    )
}
