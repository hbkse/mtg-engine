use crate::ids::SHEFET_ARCHFIEND;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Shefet Archfiend: Flying
// When this creature enters, all other creatures get -2/-2 until end of turn.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHEFET_ARCHFIEND,
        "Shefet Archfiend",
        "{5}{B}{B}",
        &["Demon"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::Pump {
            what: Objects::Matching(ObjectFilter::creature().other()),
            power: Amount::Fixed(-2),
            toughness: Amount::Fixed(-2),
        })
        .with_text("When this creature enters, all other creatures get -2/-2 until end of turn."),
    )
    .with_ability(Ability::cycling("{2}"))
}
