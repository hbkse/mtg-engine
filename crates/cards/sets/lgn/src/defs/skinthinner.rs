use crate::helpers::*;
use crate::ids::SKINTHINNER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Skinthinner: Morph {3}{B}{B} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
// When this creature is turned face up, destroy target nonblack creature. It can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SKINTHINNER, "Skinthinner", "{1}{B}", &["Zombie"], 2, 1)
        .with_ability(Ability::morph("{3}{B}{B}"))
        .with_ability(when_turned_face_up(
            vec![TargetSpec::object(
                ObjectFilter::creature().not_color(Color::Black),
            )],
            Effect::destroy_no_regeneration(Objects::Target(0)),
            "When this creature is turned face up, destroy target nonblack creature. It can't be regenerated.",
        ))
}
