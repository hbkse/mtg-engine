use crate::helpers::*;
use crate::ids::END_RAZE_FORERUNNERS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// End-Raze Forerunners: Vigilance, trample, haste
// When this creature enters, other creatures you control get +2/+2 and gain vigilance and trample until end of turn.
pub fn card() -> CardDefinition {
    let others = || Objects::Matching(creatures_you_control().other());
    CardDefinition::creature(
        END_RAZE_FORERUNNERS,
        "End-Raze Forerunners",
        "{5}{G}{G}{G}",
        &["Boar"],
        7,
        7,
    )
    .with_keywords(&[Keyword::Vigilance, Keyword::Trample, Keyword::Haste])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::Pump {
                what: others(),
                power: mtg_engine_core::effect::Amount::Fixed(2),
                toughness: mtg_engine_core::effect::Amount::Fixed(2),
            },
            Effect::gain_keyword(others(), Keyword::Vigilance),
            Effect::gain_keyword(others(), Keyword::Trample),
        ]))
        .with_text("When this creature enters, other creatures you control get +2/+2 and gain vigilance and trample until end of turn."),
    )
}
