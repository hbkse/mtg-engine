use crate::helpers::*;
use crate::ids::REALMBREAKER_THE_INVASION_TREE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Realmbreaker, the Invasion Tree: {2}, {T}: Target opponent mills three cards. Put a land card from their graveyard onto the battlefield tapped under your control. It gains "If this land would leave the battlefield, exile it instead of putting it anywhere else."
// {10}, {T}, Sacrifice Realmbreaker: Search your library for any number of Praetor cards, put them onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(
        REALMBREAKER_THE_INVASION_TREE,
        "Realmbreaker, the Invasion Tree",
        "{3}",
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap],
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(3),
                },
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::GraveyardOf(PlayerRef::Target(0)),
                    filter: ObjectFilter::card_in_graveyard().with_type(CardType::Land),
                    min: 1,
                    max: 1,
                    destination: CardDestination::BattlefieldTapped,
                    rest: RestDestination::Stay,
                    together: vec![],
                }
                .named("taken"),
                // Rule 614.1a, for as long as it stays there.
                Effect::exile_instead_of_leaving(Objects::named("taken")),
            ]),
        )
        .with_text("{2}, {T}: Target opponent mills three cards. Put a land card from their graveyard onto the battlefield tapped under your control. It gains \"If this land would leave the battlefield, exile it instead of putting it anywhere else.\""),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{10}"), Cost::Tap, Cost::SacrificeThis],
            vec![],
            Effect::search_library(
                ObjectFilter::card_in_library().subtype("Praetor"),
                u32::MAX,
                CardDestination::Battlefield,
            ),
        )
        .with_text("{10}, {T}, Sacrifice Realmbreaker: Search your library for any number of Praetor cards, put them onto the battlefield, then shuffle."),
    )
}
