use crate::ids::PHYREXIAN_AWAKENING;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::ObjectFilter;

// Phyrexian Awakening: When this enchantment enters, incubate 4. (Create an Incubator token with four +1/+1 counters on it and "{2}: Transform this token." It transforms into a 0/0 Phyrexian artifact creature.)
// Phyrexians you control have vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PHYREXIAN_AWAKENING, "Phyrexian Awakening", "{2}{W}")
        .with_ability(
            Ability::when_enters(Effect::incubate(Amount::Fixed(4)))
                .with_text("When this enchantment enters, incubate 4."),
        )
        .with_ability(Ability::grant(
            ObjectFilter::permanent().subtype("Phyrexian").you_control(),
            Keyword::Vigilance,
        ))
}
