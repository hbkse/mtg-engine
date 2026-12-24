use crate::helpers::*;
use crate::ids::CHAMPION_OF_STRAY_SOULS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Champion of Stray Souls: {3}{B}{B}, {T}, Sacrifice X other creatures: Return X target creature cards from your graveyard to the battlefield.
// {5}{B}{B}: Put this card from your graveyard on top of your library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHAMPION_OF_STRAY_SOULS,
        "Champion of Stray Souls",
        "{4}{B}{B}",
        &["Skeleton", "Warrior"],
        4,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{3}{B}{B}"),
                Cost::Tap,
                Cost::SacrificeX(creatures_you_control().other()),
            ],
            vec![TargetSpec::object(creature_card_in_your_graveyard()).exactly(Amount::X)],
            Effect::put_onto_battlefield(Objects::EachTarget),
        )
        .with_text("{3}{B}{B}, {T}, Sacrifice X other creatures: Return X target creature cards from your graveyard to the battlefield."),
    )
    .with_ability(graveyard_ability(
        vec![mana("{5}{B}{B}")],
        Effect::PutIntoLibrary {
            what: Objects::This,
            position: LibraryPosition::Top,
        },
        None,
        "{5}{B}{B}: Put this card from your graveyard on top of your library.",
    ))
}
