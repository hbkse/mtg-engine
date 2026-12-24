use crate::helpers::*;
use crate::ids::GEIST_HONORED_MONK;
use crate::token_ids;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Geist-Honored Monk: Vigilance
// Geist-Honored Monk's power and toughness are each equal to the number of creatures you control.
// When this creature enters, create two 1/1 white Spirit creature tokens with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GEIST_HONORED_MONK,
        "Geist-Honored Monk",
        "{3}{W}{W}",
        &["Human", "Monk"],
        0,
        0,
    )
    .with_keywords(&[Keyword::Vigilance])
    .star_pt(true, true)
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: count(creatures_you_control()),
            toughness: count(creatures_you_control()),
        },
    ))
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("isd", token_ids::SPIRIT_1_1_WHITE_FLYING),
            2,
        ))
        .with_text(
            "When this creature enters, create two 1/1 white Spirit creature tokens with flying.",
        ),
    )
}
