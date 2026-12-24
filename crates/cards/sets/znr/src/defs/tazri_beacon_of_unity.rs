use crate::helpers::*;
use crate::ids::TAZRI_BEACON_OF_UNITY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Tazri, Beacon of Unity: This spell costs {1} less to cast for each creature in your party.
// {2/U}{2/B}{2/R}{2/G}: Look at the top six cards of your library. You may reveal up to two Cleric, Rogue, Warrior, Wizard, and/or Ally cards from among them and put them into your hand. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    CardDefinition::creature(
        TAZRI_BEACON_OF_UNITY,
        "Tazri, Beacon of Unity",
        "{4}{W}",
        &["Human", "Warrior"],
        4,
        6,
    )
    .legendary()
    .with_ability(Ability::CostsLessBy(party_size()))
    .with_ability(
        Ability::activated(
            vec![mana("{2/U}{2/B}{2/R}{2/G}")],
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(6),
                filter: ObjectFilter::card_in_library().any_of(vec![
                    any().subtype("Cleric"),
                    any().subtype("Rogue"),
                    any().subtype("Warrior"),
                    any().subtype("Wizard"),
                    any().subtype("Ally"),
                ]),
                min: 0,
                max: 2,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            },
        )
        .with_text("{2/U}{2/B}{2/R}{2/G}: Look at the top six cards of your library. You may reveal up to two Cleric, Rogue, Warrior, Wizard, and/or Ally cards from among them and put them into your hand. Put the rest on the bottom of your library in a random order."),
    )
}
