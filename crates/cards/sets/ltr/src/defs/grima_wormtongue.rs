use crate::helpers::*;
use crate::ids::GRIMA_WORMTONGUE;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Gríma Wormtongue: Your opponents can't gain life.
// {T}, Sacrifice another creature: Target player loses 1 life. If the sacrificed creature was legendary, amass Orcs 2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRIMA_WORMTONGUE,
        "Gríma Wormtongue",
        "{2}{B}",
        &["Human", "Advisor"],
        1,
        4,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::cant_gain_life(
        Who::Opponent,
    )))
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::SacrificeMatching(creatures_you_control().other()),
            ],
            vec![TargetSpec::player()],
            Effect::seq(vec![
                lose(1, PlayerRef::Target(0)),
                // Rule 608.2h: whether it was legendary as it last existed.
                Effect::when(
                    Condition::Matches {
                        what: Objects::PermanentsPaidForCost,
                        filter: ObjectFilter::in_zone(FilterZone::Any)
                            .supertype(Supertype::Legendary),
                    },
                    Effect::amass_you("Orc", 2),
                ),
            ]),
        )
        .with_text("{T}, Sacrifice another creature: Target player loses 1 life. If the sacrificed creature was legendary, amass Orcs 2."),
    )
}
