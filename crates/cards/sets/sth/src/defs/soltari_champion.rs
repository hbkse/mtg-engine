use crate::helpers::*;
use crate::ids::SOLTARI_CHAMPION;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Soltari Champion: Shadow (This creature can block or be blocked by only creatures with shadow.)
// Whenever this creature attacks, other creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOLTARI_CHAMPION,
        "Soltari Champion",
        "{2}{W}",
        &["Soltari", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Shadow])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::Pump {
                what: Objects::Matching(creatures_you_control().other()),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            },
        )
        .with_text("Whenever this creature attacks, other creatures you control get +1/+1 until end of turn."),
    )
}
