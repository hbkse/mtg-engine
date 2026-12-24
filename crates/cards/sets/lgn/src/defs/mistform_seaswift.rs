use crate::helpers::*;
use crate::ids::MISTFORM_SEASWIFT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Mistform Seaswift: Flying
// {1}: This creature becomes the creature type of your choice until end of turn.
// Morph {1}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MISTFORM_SEASWIFT,
        "Mistform Seaswift",
        "{3}{U}",
        &["Illusion"],
        3,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{1}")],
            vec![],
            become_type_of_choice(Objects::This),
        )
        .with_text(
            "{1}: This creature becomes the creature type of your choice until end of turn.",
        ),
    )
    .with_ability(Ability::morph("{1}{U}"))
}
