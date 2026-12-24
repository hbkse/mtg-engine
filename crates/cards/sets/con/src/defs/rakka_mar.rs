use crate::helpers::*;
use crate::ids::RAKKA_MAR;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Rakka Mar: Haste
// {R}, {T}: Create a 3/1 red Elemental creature token with haste.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAKKA_MAR,
        "Rakka Mar",
        "{2}{R}{R}",
        &["Human", "Shaman"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::activated(
            vec![mana("{R}"), Cost::Tap],
            vec![],
            Effect::create_tokens(
                token("con", token_ids::ELEMENTAL_3_1_RED).with_keywords(&[Keyword::Haste]),
                1,
            ),
        )
        .with_text("{R}, {T}: Create a 3/1 red Elemental creature token with haste."),
    )
}
