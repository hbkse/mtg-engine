use crate::helpers::*;
use crate::ids::CLOUDGOAT_RANGER;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Cloudgoat Ranger: When this creature enters, create three 1/1 white Kithkin Soldier creature tokens.
// Tap three untapped Kithkin you control: This creature gets +2/+0 and gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLOUDGOAT_RANGER,
        "Cloudgoat Ranger",
        "{3}{W}{W}",
        &["Giant", "Warrior", "Ranger"],
        3,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("lrw", token_ids::KITHKIN_SOLDIER),
            3,
        ))
        .with_text("When this creature enters, create three 1/1 white Kithkin Soldier creature tokens."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::tap_matching(ObjectFilter::permanent()
                    .subtype("Kithkin")
                    .you_control()
                    .tapped(false), 3)],
            vec![],
            Effect::seq(vec![
                Effect::pump_self(2, 0),
                Effect::gain_keyword(Objects::This, Keyword::Flying),
            ]),
        )
        .with_text("Tap three untapped Kithkin you control: This creature gets +2/+0 and gains flying until end of turn."),
    )
}
