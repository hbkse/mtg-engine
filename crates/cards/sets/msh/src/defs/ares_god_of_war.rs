use crate::ids::ARES_GOD_OF_WAR;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Ares, God of War: Ares attacks each combat if able.
// Whenever an attacking creature you control dies, return that card to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARES_GOD_OF_WAR,
        "Ares, God of War",
        "{1}{B}{R}",
        &["God", "Warrior", "Villain"],
        4,
        3,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().you_control().attacking()),
            vec![],
            Effect::ReturnToHand(Objects::Triggering),
        )
        .with_text("Whenever an attacking creature you control dies, return that card to its owner's hand."),
    )
}
