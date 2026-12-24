use crate::helpers::*;
use crate::ids::MOTHDUST_CHANGELING;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Mothdust Changeling: Changeling (This card is every creature type.)
// Tap an untapped creature you control: This creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOTHDUST_CHANGELING,
        "Mothdust Changeling",
        "{U}",
        &["Shapeshifter"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Changeling])
    .with_ability(
        Ability::activated(
            // Rule 302.6: no {T} symbol, so summoning sickness doesn't apply.
            vec![Cost::tap_matching(creatures_you_control().tapped(false), 1)],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Flying),
        )
        .with_text(
            "Tap an untapped creature you control: This creature gains flying until end of turn.",
        ),
    )
}
