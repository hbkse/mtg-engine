use crate::helpers::*;
use crate::ids::CAMPFIRE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Campfire: {1}, {T}: You gain 2 life.
// {2}, {T}, Exile this artifact: Put all commanders you own from the command zone and from your graveyard into your hand. Then shuffle your graveyard into your library.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CAMPFIRE, "Campfire", "{1}")
        .with_ability(
            Ability::activated(vec![mana("{1}"), Cost::Tap], vec![], Effect::gain_life(2))
                .with_text("{1}, {T}: You gain 2 life."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap, Cost::ExileThis],
                vec![],
                Effect::seq(vec![
                    Effect::ReturnToHand(Objects::Matching(
                        ObjectFilter::in_zone(FilterZone::Any).any_of(
                            [FilterZone::Command, FilterZone::Graveyard]
                                .map(|zone| ObjectFilter::in_zone(zone).commander().you_own())
                                .to_vec(),
                        ),
                    )),
                    Effect::PutIntoLibrary {
                        what: Objects::Matching(ObjectFilter::card_in_graveyard().you_own()),
                        position: LibraryPosition::Shuffled,
                    },
                ]),
            )
            .with_text("{2}, {T}, Exile this artifact: Put all commanders you own from the command zone and from your graveyard into your hand. Then shuffle your graveyard into your library."),
        )
}
