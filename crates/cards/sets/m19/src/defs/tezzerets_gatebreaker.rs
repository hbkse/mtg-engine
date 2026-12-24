use crate::helpers::*;
use crate::ids::TEZZERETS_GATEBREAKER;
use mtg_engine_core::ability::{Ability, Cost, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Tezzeret's Gatebreaker: When this artifact enters, look at the top five cards of your library. You may reveal a blue or artifact card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.
// {5}{U}, {T}, Sacrifice this artifact: Creatures you control can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TEZZERETS_GATEBREAKER, "Tezzeret's Gatebreaker", "{4}")
        .with_ability(
            Ability::when_enters(Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(5),
                filter: ObjectFilter::card_in_library().any_of(vec![
                    ObjectFilter::card_in_library().color(Color::Blue),
                    ObjectFilter::card_in_library().with_type(CardType::Artifact),
                ]),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            })
            .with_text("When this artifact enters, look at the top five cards of your library. You may reveal a blue or artifact card from among them and put it into your hand. Put the rest on the bottom of your library in a random order."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{5}{U}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                // Rule 611.2c: not a characteristic, so it also covers
                // creatures you control later this turn (a player ability
                // until end of turn).
                Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Restriction {
                        filter: ObjectFilter::creature().you_control(),
                        restriction: Restriction::CantBeBlocked,
                    })]),
            )
            .with_text("{5}{U}, {T}, Sacrifice this artifact: Creatures you control can't be blocked this turn."),
        )
}
