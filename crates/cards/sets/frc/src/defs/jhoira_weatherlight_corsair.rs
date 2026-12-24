use crate::helpers::*;
use crate::ids::JHOIRA_WEATHERLIGHT_CORSAIR;
use mtg_engine_core::Name;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, Effect, LibraryPosition, Objects, PlayerRef, Quantity, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Jhoira, Weatherlight Corsair: Whenever Jhoira enters or attacks, target opponent reveals cards from the top of their library until they reveal a historic permanent card. You put that card onto the battlefield under your control and lose life equal to that permanent's mana value. That player puts the rest of the revealed cards on the bottom of their library in a random order. (Artifacts, legendaries, and Sagas are historic.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JHOIRA_WEATHERLIGHT_CORSAIR,
        "Jhoira, Weatherlight Corsair",
        "{4}{B}{B}",
        &["Human", "Pirate"],
        4,
        5,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::RevealUntil {
                    player: PlayerRef::Target(0),
                    // Rule 700.6.
                    filter: permanent_card(FilterZone::Library).historic(),
                    destination: CardDestination::Stay,
                    rest: RestDestination::Stay,
                    count: None,
                    choose: None,
                }
                .named("historic"),
                Effect::put_onto_battlefield(Objects::named("historic")).named("entered"),
                Effect::LoseLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Quantity {
                        of: Objects::named("entered"),
                        what: Quantity::ManaValue,
                    },
                },
                Effect::PutIntoLibrary {
                    what: Objects::Matching(
                        ObjectFilter::card_in_library().among(Objects::Called(Name::ALL_REVEALED)),
                    ),
                    position: LibraryPosition::BottomInRandomOrder,
                },
            ]),
        )
        .with_text("Whenever Jhoira enters or attacks, target opponent reveals cards from the top of their library until they reveal a historic permanent card. You put that card onto the battlefield under your control and lose life equal to that permanent's mana value. That player puts the rest of the revealed cards on the bottom of their library in a random order."),
    )
}
