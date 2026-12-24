use crate::ids::SOKKAS_CHARGE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Sokka's Charge: During your turn, Allies you control have double strike and lifelink.
pub fn card() -> CardDefinition {
    // Rule 109.2: "Allies" without "creature" is any permanent with the subtype.
    let allies = || ObjectFilter::permanent().subtype("Ally").you_control();
    let on_your_turn = |keyword| {
        Ability::as_long_as(
            Condition::YourTurn,
            StaticAbility::GrantAbility {
                filter: allies(),
                ability: Box::new(Ability::Keyword(keyword)),
            },
        )
    };
    CardDefinition::enchantment(SOKKAS_CHARGE, "Sokka's Charge", "{3}{W}")
        .with_ability(on_your_turn(Keyword::DoubleStrike))
        .with_ability(on_your_turn(Keyword::Lifelink))
}
