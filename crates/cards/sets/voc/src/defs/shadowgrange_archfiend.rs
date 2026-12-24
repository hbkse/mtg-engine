use crate::ids::SHADOWGRANGE_ARCHFIEND;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Shadowgrange Archfiend: When this creature enters, each opponent sacrifices a creature with the greatest power among creatures they control. You gain life equal to the greatest power among creatures sacrificed this way.
// Madness—{2}{B}, Pay 8 life. (If you discard this card, discard it into exile. When you do, cast it for its madness cost or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHADOWGRANGE_ARCHFIEND,
        "Shadowgrange Archfiend",
        "{6}{B}",
        &["Demon"],
        8,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::seq(vec![
                Effect::PlayerSacrifices {
                    player: PlayerRef::EachOpponent,
                    filter: ObjectFilter::creature().greatest_power_among_its_controllers(),
                    count: Amount::Fixed(1),
                }
                .named("sacrificed"),
                // Rule 608.2h: as it last existed. Two players: one creature
                // at most, so its power is the greatest.
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Aggregate {
                        over: Objects::named("sacrificed"),
                        what: Aggregate::TotalPowerAsLastExisted,
                    },
                },
            ]),
        )
        .with_text("When this creature enters, each opponent sacrifices a creature with the greatest power among creatures they control. You gain life equal to the greatest power among creatures sacrificed this way."),
    )
    .with_madness_costs("{2}{B}", vec![Cost::PayLife(8)])
}
