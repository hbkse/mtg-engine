use crate::ids::AMPLIFIRE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, Effect, LibraryPosition, Objects, PlayerRef, Quantity, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Amplifire: At the beginning of your upkeep, reveal cards from the top of your library until you reveal a creature card. Until your next turn, this creature's base power becomes twice that card's power and its base toughness becomes twice that card's toughness. Put the revealed cards on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    let doubled = |what: Quantity| {
        Amount::Scaled(
            Box::new(Amount::Quantity {
                of: Objects::named("revealed"),
                what,
            }),
            2,
        )
    };
    CardDefinition::creature(AMPLIFIRE, "Amplifire", "{2}{R}{R}", &["Elemental"], 1, 1)
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::seq(vec![
                    // The creature stays on top while the rest stay put: all
                    // the revealed cards are tracked and go to the bottom
                    // together afterwards.
                    Effect::RevealUntil {
                        player: PlayerRef::Controller,
                        filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                        destination: CardDestination::TopOfLibrary,
                        rest: RestDestination::Stay,
                        count: None,
                        choose: None,
                    }.named("revealed"),
                    Effect::UntilYourNextTurn(Box::new(Effect::set_base_power_toughness(
                        Objects::This,
                        doubled(Quantity::Power),
                        doubled(Quantity::Toughness),
                        false,
                    ))),
                    Effect::PutIntoLibrary {
                        what: Objects::named("all revealed"),
                        position: LibraryPosition::BottomInRandomOrder,
                    },
                ]),
            )
            .with_text("At the beginning of your upkeep, reveal cards from the top of your library until you reveal a creature card. Until your next turn, this creature's base power becomes twice that card's power and its base toughness becomes twice that card's toughness. Put the revealed cards on the bottom of your library in a random order."),
        )
}
