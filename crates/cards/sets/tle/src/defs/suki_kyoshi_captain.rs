use crate::helpers::*;
use crate::ids::SUKI_KYOSHI_CAPTAIN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Suki, Kyoshi Captain: Other Warriors you control get +1/+1.
// {3}{W}: Attacking Warriors you control gain double strike until end of turn.
pub fn card() -> CardDefinition {
    // Rule 109.2: "Warriors" without "creature" is any permanent with the subtype.
    let warriors = || ObjectFilter::permanent().subtype("Warrior").you_control();
    CardDefinition::creature(
        SUKI_KYOSHI_CAPTAIN,
        "Suki, Kyoshi Captain",
        "{2}{W}",
        &["Human", "Warrior", "Ally"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::anthem(warriors().other(), 1, 1))
    .with_ability(
        Ability::activated(
            vec![mana("{3}{W}")],
            vec![],
            Effect::gain_keyword(
                Objects::Matching(warriors().attacking()),
                Keyword::DoubleStrike,
            ),
        )
        .with_text("{3}{W}: Attacking Warriors you control gain double strike until end of turn."),
    )
}
