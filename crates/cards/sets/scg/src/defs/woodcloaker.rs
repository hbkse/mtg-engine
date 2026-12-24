use crate::helpers::*;
use crate::ids::WOODCLOAKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Woodcloaker: Morph {2}{G}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
// When this creature is turned face up, target creature gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WOODCLOAKER, "Woodcloaker", "{5}{G}", &["Elf"], 3, 3)
        .with_ability(Ability::morph("{2}{G}{G}"))
        .with_ability(when_turned_face_up(
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
            "When this creature is turned face up, target creature gains trample until end of turn.",
        ))
}
