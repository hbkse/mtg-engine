use crate::helpers::*;
use crate::ids::GIXS_COMMAND;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Gix's Command: Choose two —
// • Put two +1/+1 counters on up to one creature. It gains lifelink until end of turn.
// • Destroy each creature with power 2 or less.
// • Return up to two creature cards from your graveyard to your hand.
// • Each opponent sacrifices a creature with the greatest power among creatures they control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GIXS_COMMAND, "Gix's Command", "{3}{B}{B}").modal_choose(
        2,
        false,
        vec![
            (
                vec![],
                Effect::seq(vec![
                    Effect::ChooseObjects {
                        chooser: PlayerRef::Controller,
                        filter: ObjectFilter::creature(),
                        count: Amount::Fixed(1),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: true,
                        together: vec![],
                    }
                    .named("chosen"),
                    plus_one(Objects::named("chosen"), 2),
                    Effect::gain_keyword(Objects::named("chosen"), Keyword::Lifelink),
                ]),
            ),
            (
                vec![],
                Effect::Destroy(Objects::Matching(ObjectFilter::creature().max_power(2))),
            ),
            (
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Graveyard,
                    filter: ObjectFilter::card_in_graveyard()
                        .you_own()
                        .with_type(CardType::Creature),
                    min: 0,
                    max: 2,
                    destination: CardDestination::Hand,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            ),
            (
                vec![],
                Effect::PlayerSacrifices {
                    player: PlayerRef::EachOpponent,
                    filter: ObjectFilter::creature().greatest_power_among_its_controllers(),
                    count: Amount::Fixed(1),
                },
            ),
        ],
    )
}
