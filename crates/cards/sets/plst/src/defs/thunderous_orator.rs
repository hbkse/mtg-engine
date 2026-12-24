use crate::helpers::*;
use crate::ids::THUNDEROUS_ORATOR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Thunderous Orator: Vigilance
// Whenever this creature attacks, it gains flying until end of turn if you control a creature with flying. The same is true for first strike, double strike, deathtouch, indestructible, lifelink, menace, and trample.
pub fn card() -> CardDefinition {
    let keywords = [
        Keyword::Flying,
        Keyword::FirstStrike,
        Keyword::DoubleStrike,
        Keyword::Deathtouch,
        Keyword::Indestructible,
        Keyword::Lifelink,
        Keyword::Menace,
        Keyword::Trample,
    ];
    CardDefinition::creature(
        THUNDEROUS_ORATOR,
        "Thunderous Orator",
        "{1}{W}",
        &["Kor", "Wizard"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::when_attacks(Effect::seq(
            keywords
                .iter()
                .map(|k| {
                    Effect::when(
                        you_control_one(creatures_you_control().with_keyword(*k)),
                        Effect::gain_keyword(Objects::This, *k),
                    )
                })
                .collect(),
        ))
        .with_text("Whenever this creature attacks, it gains flying until end of turn if you control a creature with flying. The same is true for first strike, double strike, deathtouch, indestructible, lifelink, menace, and trample."),
    )
}
