use crate::helpers::*;
use crate::ids::THELONITE_HERMIT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Thelonite Hermit: All Saprolings get +1/+1.
// Morph {3}{G}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
// When this creature is turned face up, create four 1/1 green Saproling creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THELONITE_HERMIT,
        "Thelonite Hermit",
        "{3}{G}",
        &["Elf", "Shaman"],
        1,
        1,
    )
    .with_ability(Ability::anthem(
        ObjectFilter::permanent().subtype("Saproling"),
        1,
        1,
    ))
    .with_ability(Ability::morph("{3}{G}{G}"))
    .with_ability(
        Ability::triggered(
            Trigger::turned_face_up(),
            vec![],
            Effect::create_tokens(token("tsp", token_ids::SAPROLING), 4),
        )
        .with_text("When this creature is turned face up, create four 1/1 green Saproling creature tokens."),
    )
}
