use crate::helpers::*;
use crate::ids::KALONIAN_TWINGROVE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Kalonian Twingrove: Kalonian Twingrove's power and toughness are each equal to the number of Forests you control.
// When this creature enters, create a green Treefolk Warrior creature token with "This token's power and toughness are each equal to the number of Forests you control."
pub fn card() -> CardDefinition {
    let forests = || count(ObjectFilter::permanent().subtype("Forest").you_control());
    CardDefinition::creature(
        KALONIAN_TWINGROVE,
        "Kalonian Twingrove",
        "{5}{G}",
        &["Treefolk", "Warrior"],
        0,
        0,
    )
    .star_pt(true, true)
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: forests(),
            toughness: forests(),
        },
    ))
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("m15", token_ids::TREEFOLK_WARRIOR),
            1,
        ))
        .with_text("When this creature enters, create a green Treefolk Warrior creature token with \"This token's power and toughness are each equal to the number of Forests you control.\""),
    )
}
