use crate::ids::GREATBOW_DOYEN;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Greatbow Doyen: Other Archer creatures you control get +1/+1.
// Whenever an Archer you control deals damage to a creature, that Archer deals that much damage to that creature's controller.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GREATBOW_DOYEN,
        "Greatbow Doyen",
        "{4}{G}",
        &["Elf", "Archer"],
        2,
        4,
    )
    .with_ability(Ability::anthem(
        ObjectFilter::creature()
            .you_control()
            .other()
            .subtype("Archer"),
        1,
        1,
    ))
    .with_ability(
        // An Archer permanent, not a spell, combat damage or not.
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::permanent().subtype("Archer").you_control(),
                None,
                DamageRecipient::Creature,
            ),
            vec![],
            Effect::DealDamage {
                from: Objects::TriggeringOther,
                to: DamageTo::Players(PlayerRef::ControllerOf(That::Triggering)),
                amount: Amount::EventAmount,
            },
        )
        .with_text("Whenever an Archer you control deals damage to a creature, that Archer deals that much damage to that creature's controller."),
    )
}
