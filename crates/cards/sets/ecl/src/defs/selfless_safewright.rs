use crate::ids::SELFLESS_SAFEWRIGHT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Selfless Safewright: Flash
// Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// When this creature enters, choose a creature type. Other permanents you control of that type gain hexproof and indestructible until end of turn.
pub fn card() -> CardDefinition {
    let of_that_type = || {
        Objects::Matching(
            ObjectFilter::permanent()
                .you_control()
                .other()
                .chosen_type(),
        )
    };
    CardDefinition::creature(
        SELFLESS_SAFEWRIGHT,
        "Selfless Safewright",
        "{3}{G}{G}",
        &["Elf", "Warrior"],
        4,
        2,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Convoke])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::ChooseCreatureType,
            Effect::gain_keyword(of_that_type(), Keyword::Hexproof),
            Effect::gain_keyword(of_that_type(), Keyword::Indestructible),
        ]))
        .with_text("When this creature enters, choose a creature type. Other permanents you control of that type gain hexproof and indestructible until end of turn."),
    )
}
