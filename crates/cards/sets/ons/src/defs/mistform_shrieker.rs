use crate::helpers::*;
use crate::ids::MISTFORM_SHRIEKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Mistform Shrieker: Flying
// {1}: This creature becomes the creature type of your choice until end of turn.
// Morph {3}{U}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MISTFORM_SHRIEKER,
        "Mistform Shrieker",
        "{3}{U}{U}",
        &["Illusion"],
        3,
        3,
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
    .with_ability(Ability::morph("{3}{U}{U}"))
}
