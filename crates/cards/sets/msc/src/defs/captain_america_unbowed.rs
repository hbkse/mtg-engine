use crate::ids::CAPTAIN_AMERICA_UNBOWED;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Captain America, Unbowed: Flash
// When Captain America enters, Soldiers and Heroes you control gain indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAPTAIN_AMERICA_UNBOWED,
        "Captain America, Unbowed",
        "{3}{W}",
        &["Human", "Soldier", "Hero"],
        3,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::when_enters(Effect::gain_keyword(
            Objects::Matching(
                ObjectFilter::permanent()
                    .subtype("Soldier")
                    .subtype("Hero")
                    .you_control(),
            ),
            Keyword::Indestructible,
        ))
        .with_text("When Captain America enters, Soldiers and Heroes you control gain indestructible until end of turn."),
    )
}
