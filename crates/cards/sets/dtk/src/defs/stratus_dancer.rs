use crate::helpers::*;
use crate::ids::STRATUS_DANCER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Stratus Dancer: Flying
// Megamorph {1}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its megamorph cost and put a +1/+1 counter on it.)
// When this creature is turned face up, counter target instant or sorcery spell.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STRATUS_DANCER,
        "Stratus Dancer",
        "{1}{U}",
        &["Djinn", "Monk"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::megamorph("{1}{U}"))
    .with_ability(
        Ability::triggered(
            Trigger::turned_face_up(),
            vec![TargetSpec::object(instant_or_sorcery_spell())],
            Effect::counter(0),
        )
        .with_text(
            "When this creature is turned face up, counter target instant or sorcery spell.",
        ),
    )
}
