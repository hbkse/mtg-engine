use crate::helpers::*;
use crate::ids::ALLIED_TEAMWORK;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Allied Teamwork: When this enchantment enters, create a 1/1 white Ally creature token.
// Allies you control get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ALLIED_TEAMWORK, "Allied Teamwork", "{2}{W}")
        .with_ability(
            Ability::when_enters(create_ally(1))
                .with_text("When this enchantment enters, create a 1/1 white Ally creature token."),
        )
        // Rule 109.2: "Allies" without "creature" is any permanent with the subtype.
        .with_ability(Ability::anthem(
            ObjectFilter::permanent().subtype("Ally").you_control(),
            1,
            1,
        ))
}
