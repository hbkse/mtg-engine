use crate::helpers::*;
use crate::ids::EPHARAS_ENLIGHTENMENT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Ephara's Enlightenment: Enchant creature
// When this Aura enters, put a +1/+1 counter on enchanted creature.
// Enchanted creature has flying.
// Whenever a creature you control enters, you may return this Aura to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        EPHARAS_ENLIGHTENMENT,
        "Ephara's Enlightenment",
        "{1}{W}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            put_counters(Objects::Attached, CounterKind::PlusOnePlusOne, 1),
        )
        .with_text("When this Aura enters, put a +1/+1 counter on enchanted creature."),
    )
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
    .with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control()),
            vec![],
            // Only while it's still on the battlefield (400.7).
            Effect::Optional {
                effect: Box::new(Effect::ReturnToHand(Objects::Matching(
                    ObjectFilter::attached_self(),
                ))),
            },
        )
        .with_text(
            "Whenever a creature you control enters, you may return this Aura to its owner's hand.",
        ),
    )
}
