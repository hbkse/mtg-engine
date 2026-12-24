use crate::helpers::*;
use crate::ids::MISTFORM_WAKECASTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Mistform Wakecaster: Flying
// {1}: This creature becomes the creature type of your choice until end of turn.
// {2}{U}{U}, {T}: Choose a creature type. Each creature you control becomes that type until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MISTFORM_WAKECASTER,
        "Mistform Wakecaster",
        "{4}{U}",
        &["Illusion"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{1}")],
            vec![],
            become_type_of_choice(Objects::This),
        )
        .with_text("{1}: This creature becomes the creature type of your choice until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{U}{U}"), Cost::Tap],
            vec![],
            become_type_of_choice(Objects::Matching(creatures_you_control())),
        )
        .with_text("{2}{U}{U}, {T}: Choose a creature type. Each creature you control becomes that type until end of turn."),
    )
}
