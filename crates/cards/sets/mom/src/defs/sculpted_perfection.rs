use crate::ids::SCULPTED_PERFECTION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::ObjectFilter;

// Sculpted Perfection: When this enchantment enters, incubate 2. (Create an Incubator token with two +1/+1 counters on it and "{2}: Transform this token." It transforms into a 0/0 Phyrexian artifact creature.)
// Phyrexians you control get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SCULPTED_PERFECTION, "Sculpted Perfection", "{2}{W}{B}")
        .with_ability(
            Ability::when_enters(Effect::incubate(Amount::Fixed(2)))
                .with_text("When this enchantment enters, incubate 2."),
        )
        .with_ability(Ability::anthem(
            ObjectFilter::permanent().subtype("Phyrexian").you_control(),
            1,
            1,
        ))
}
