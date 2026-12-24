use crate::ids::MISTFIRE_WEAVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Mistfire Weaver: Flying
// Morph {2}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
// When this creature is turned face up, target creature you control gains hexproof until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MISTFIRE_WEAVER, "Mistfire Weaver", "{3}{U}", &["Djinn", "Wizard"], 3, 1)
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::morph("{2}{U}"))
    .with_ability(
        Ability::triggered(
            Trigger::turned_face_up(),
            vec![TargetSpec::creature().you_control()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Hexproof),
        )
        .with_text("When this creature is turned face up, target creature you control gains hexproof until end of turn."),
    )
}
