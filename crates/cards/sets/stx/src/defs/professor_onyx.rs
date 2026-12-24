use crate::helpers::*;
use crate::ids::PROFESSOR_ONYX;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, ResolutionCost, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Professor Onyx: Magecraft — Whenever you cast or copy an instant or sorcery spell, each opponent loses 2 life and you gain 2 life.
// +1: You lose 1 life. Look at the top three cards of your library. Put one of them into your hand and the rest into your graveyard.
// −3: Each opponent sacrifices a creature with the greatest power among creatures that player controls.
// −8: Each opponent may discard a card. If they don't, they lose 3 life. Repeat this process six more times.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(PROFESSOR_ONYX, "Professor Onyx", "{4}{B}{B}", "Liliana", 5)
        .legendary()
        .with_ability(
            Ability::triggered(magecraft(), vec![], drain(2)).with_text(
                "Magecraft — Whenever you cast or copy an instant or sorcery spell, each opponent loses 2 life and you gain 2 life.",
            ),
        )
        .with_ability(
            Ability::loyalty(
                1,
                vec![],
                Effect::seq(vec![
                    lose(1, PlayerRef::Controller),
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::TopOfLibrary(3),
                        filter: ObjectFilter::card_in_library(),
                        min: 1,
                        max: 1,
                        destination: CardDestination::Hand,
                        rest: RestDestination::Graveyard,
                        together: vec![],
                    },
                ]),
            )
            .with_text("+1: You lose 1 life. Look at the top three cards of your library. Put one of them into your hand and the rest into your graveyard."),
        )
        .with_ability(
            Ability::loyalty(
                -3,
                vec![],
                Effect::PlayerSacrifices {
                    player: PlayerRef::EachOpponent,
                    filter: ObjectFilter::creature().greatest_power_among_its_controllers(),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("−3: Each opponent sacrifices a creature with the greatest power among creatures that player controls."),
        )
        .with_ability(
            Ability::loyalty(
                -8,
                vec![],
                Effect::Repeat {
                    times: Amount::Fixed(7),
                    effect: Box::new(Effect::ForEachPlayer {
                        players: PlayerRef::EachOpponent,
                        effect: Box::new(Effect::PayOrElse {
                            payer: PlayerRef::ThatPlayer,
                            cost: ResolutionCost::Discard { count: 1 },
                            then: None,
                            otherwise: Some(Box::new(lose(3, PlayerRef::ThatPlayer))),
                        }),
                    }),
                },
            )
            .with_text("−8: Each opponent may discard a card. If they don't, they lose 3 life. Repeat this process six more times."),
        )
}
