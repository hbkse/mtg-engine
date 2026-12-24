use crate::ids::MARAUDING_DREADSHIP;
use mtg_engine_core::ability::{Ability, Keyword::Haste};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};

// Marauding Dreadship: Haste
// When this Vehicle enters, incubate 2. (Create an Incubator token with two +1/+1 counters on it and "{2}: Transform this token." It transforms into a 0/0 Phyrexian artifact creature.)
// Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MARAUDING_DREADSHIP, "Marauding Dreadship", "{2}{R}")
        .with_subtypes(&["Vehicle"])
        .with_pt(4, 1)
        .with_keywords(&[Haste])
        .with_ability(
            Ability::when_enters(Effect::incubate(Amount::Fixed(2)))
                .with_text("When this Vehicle enters, incubate 2."),
        )
        .with_ability(Ability::crew(2))
}
