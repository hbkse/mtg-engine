use crate::helpers::*;
use crate::ids::MISCHIEVOUS_QUANAR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Mischievous Quanar: {3}{U}{U}: Turn this creature face down.
// Morph {1}{U}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
// When this creature is turned face up, copy target instant or sorcery spell. You may choose new targets for that copy.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MISCHIEVOUS_QUANAR,
        "Mischievous Quanar",
        "{4}{U}",
        &["Beast"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{U}{U}")],
            vec![],
            Effect::TurnFaceDown(Objects::This),
        )
        .with_text("{3}{U}{U}: Turn this creature face down."),
    )
    .with_ability(Ability::morph("{1}{U}{U}"))
    .with_ability(when_turned_face_up(
        vec![TargetSpec::object(instant_or_sorcery_spell())],
        Effect::copy_spell(0),
        "When this creature is turned face up, copy target instant or sorcery spell. You may choose new targets for that copy.",
    ))
}
