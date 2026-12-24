use crate::helpers::*;
use crate::ids::MISTFORM_DREAMER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Mistform Dreamer: Flying
// {1}: This creature becomes the creature type of your choice until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MISTFORM_DREAMER,
        "Mistform Dreamer",
        "{2}{U}",
        &["Illusion"],
        2,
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
}
