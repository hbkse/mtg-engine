use crate::helpers::mana;
use crate::ids::POLYGRAPH_ORB;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, ResolutionCost, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Polygraph Orb: When this artifact enters, look at the top four cards of your library. Put two of them into your hand and the rest into your graveyard. You lose 2 life.
// {2}, {T}, Collect evidence 3: Each opponent loses 3 life unless they discard a card or sacrifice a creature. (To collect evidence 3, exile cards with total mana value 3 or greater from your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(POLYGRAPH_ORB, "Polygraph Orb", "{4}{B}")
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(4),
                    filter: ObjectFilter::in_zone(FilterZone::Library),
                    min: 2,
                    max: 2,
                    destination: CardDestination::Hand,
                    rest: RestDestination::Graveyard,
                    together: vec![],
                },
                Effect::LoseLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Fixed(2),
                },
            ]))
            .with_text("When this artifact enters, look at the top four cards of your library. Put two of them into your hand and the rest into your graveyard. You lose 2 life."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap, Cost::collect_evidence(3)],
                vec![],
                Effect::ForEachPlayer {
                    players: PlayerRef::EachOpponent,
                    effect: Box::new(Effect::PayOrElse {
                        payer: PlayerRef::ThatPlayer,
                        cost: ResolutionCost::OneOf(vec![
                            ResolutionCost::Discard { count: 1 },
                            ResolutionCost::Sacrifice {
                                filter: ObjectFilter::creature(),
                            },
                        ]),
                        then: None,
                        otherwise: Some(Box::new(Effect::LoseLife {
                            player: PlayerRef::ThatPlayer,
                            amount: Amount::Fixed(3),
                        })),
                    }),
                },
            )
            .with_text("{2}, {T}, Collect evidence 3: Each opponent loses 3 life unless they discard a card or sacrifice a creature."),
        )
}
