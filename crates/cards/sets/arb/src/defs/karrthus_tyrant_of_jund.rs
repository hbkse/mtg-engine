use crate::ids::KARRTHUS_TYRANT_OF_JUND;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Karrthus, Tyrant of Jund: Flying, haste
// When Karrthus enters, gain control of all Dragons, then untap all Dragons.
// Other Dragon creatures you control have haste.
pub fn card() -> CardDefinition {
    let dragons = || ObjectFilter::permanent().subtype("Dragon");
    CardDefinition::creature(
        KARRTHUS_TYRANT_OF_JUND,
        "Karrthus, Tyrant of Jund",
        "{4}{B}{R}{G}",
        &["Dragon"],
        7,
        7,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Haste])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::GainControl {
                what: Objects::Matching(dragons()),
                player: PlayerRef::Controller,
                until_end_of_turn: false,
            },
            Effect::Untap(Objects::Matching(dragons())),
        ]))
        .with_text("When Karrthus enters, gain control of all Dragons, then untap all Dragons."),
    )
    .with_ability(Ability::grant(
        ObjectFilter::creature()
            .subtype("Dragon")
            .you_control()
            .other(),
        Keyword::Haste,
    ))
}
