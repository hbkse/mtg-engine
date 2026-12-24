use crate::ids::GIFT_OF_COMPLEATION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::ObjectFilter;

// Gift of Compleation: When this enchantment enters, incubate 3. (Create an Incubator token with three +1/+1 counters on it and "{2}: Transform this token." It transforms into a 0/0 Phyrexian artifact creature.)
// Whenever a Phyrexian you control dies, surveil 1. (Look at the top card of your library. You may put that card into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GIFT_OF_COMPLEATION, "Gift of Compleation", "{1}{B}")
        .with_ability(
            Ability::when_enters(Effect::incubate(Amount::Fixed(3)))
                .with_text("When this enchantment enters, incubate 3."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::permanent().subtype("Phyrexian").you_control()),
                vec![],
                Effect::surveil(1),
            )
            .with_text("Whenever a Phyrexian you control dies, surveil 1."),
        )
}
