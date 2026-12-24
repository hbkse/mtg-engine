use crate::helpers::*;
use crate::ids::SCAVENGING_OOZE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Scavenging Ooze: {G}: Exile target card from a graveyard. If it was a creature card, put a +1/+1 counter on this creature and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCAVENGING_OOZE,
        "Scavenging Ooze",
        "{1}{G}",
        &["Ooze"],
        2,
        2,
    )
    .with_ability(Ability::activated(
        vec![mana("{G}")],
        vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
        Effect::if_else(
            Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::in_zone(mtg_engine_core::target::FilterZone::Any)
                    .with_type(Creature),
            },
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)),
                Effect::plus_one_counters_on_self(1),
                Effect::gain_life(1),
            ]),
            Effect::exile(Objects::Target(0)),
        ),
    ).with_text("{G}: Exile target card from a graveyard. If it was a creature card, put a +1/+1 counter on this creature and you gain 1 life."))
}
