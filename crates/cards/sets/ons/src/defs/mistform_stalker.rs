use crate::helpers::*;
use crate::ids::MISTFORM_STALKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Mistform Stalker: {1}: This creature becomes the creature type of your choice until end of turn.
// {2}{U}{U}: This creature gets +2/+2 and gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MISTFORM_STALKER,
        "Mistform Stalker",
        "{1}{U}",
        &["Illusion"],
        1,
        1,
    )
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
    .with_ability(
        Ability::activated(
            vec![mana("{2}{U}{U}")],
            vec![],
            pump_and_grant(Objects::This, 2, 2, Keyword::Flying),
        )
        .with_text("{2}{U}{U}: This creature gets +2/+2 and gains flying until end of turn."),
    )
}
