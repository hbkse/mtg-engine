use crate::helpers::*;
use crate::ids::DARK_SUPPLICANT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dark Supplicant: {T}, Sacrifice three Clerics: Search your graveyard, hand, and/or library for a card named Scion of Darkness and put it onto the battlefield. If you search your library this way, shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DARK_SUPPLICANT,
        "Dark Supplicant",
        "{B}",
        &["Human", "Cleric"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::sacrifice_permanents(of_type("Cleric"), 3, vec![]),
            ],
            vec![],
            Effect::search_and_or(
                vec![
                    CardSource::Graveyard,
                    CardSource::HandOf(PlayerRef::Controller),
                    CardSource::Library,
                ],
                |from| Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from,
                    filter: ObjectFilter::in_zone(FilterZone::Any).named("Scion of Darkness"),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::ShuffleLibrary,
                    together: vec![],
                },
            ),
        )
        .with_text("{T}, Sacrifice three Clerics: Search your graveyard, hand, and/or library for a card named Scion of Darkness and put it onto the battlefield. If you search your library this way, shuffle."),
    )
}
