use crate::helpers::*;
use crate::ids::SIERRA_NUKAS_BIGGEST_FAN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Sierra, Nuka's Biggest Fan: The Nuka-Cola Challenge — Whenever one or more creatures you control deal combat damage to a player, put a quest counter on Sierra and create a Food token.
// Whenever you sacrifice a Food, target creature you control gets +X/+X until end of turn, where X is the number of quest counters on Sierra.
pub fn card() -> CardDefinition {
    let quests = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(named("quest")),
    };
    CardDefinition::creature(SIERRA_NUKAS_BIGGEST_FAN, "Sierra, Nuka's Biggest Fan", "{3}{W}", &["Human", "Citizen"], 3, 4)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::OneOrMore(
                    EventFilter::new(EventKind::DamageDealt)
                        .source(creatures_you_control())
                        .by(Who::Any)
                        .with(EventPredicate::Combat(true)),
                ),
                vec![],
                Effect::seq(vec![
                    put_counters(Objects::This, named("quest"), 1),
                    Effect::create_tokens(token("pip", token_ids::FOOD), 1),
                ]),
            )
            .with_text("The Nuka-Cola Challenge — Whenever one or more creatures you control deal combat damage to a player, put a quest counter on Sierra and create a Food token."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::Sacrificed)
                        .by(Who::You)
                        .object(ObjectFilter::in_zone(FilterZone::Any).subtype("Food")),
                ),
                vec![TargetSpec::creature().you_control()],
                Effect::Pump {
                    what: Objects::Target(0),
                    power: quests(),
                    toughness: quests(),
                },
            )
            .with_text("Whenever you sacrifice a Food, target creature you control gets +X/+X until end of turn, where X is the number of quest counters on Sierra."),
        )
}
