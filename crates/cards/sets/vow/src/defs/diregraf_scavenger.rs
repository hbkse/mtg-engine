use crate::helpers::*;
use crate::ids::DIREGRAF_SCAVENGER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Diregraf Scavenger: Deathtouch
// When this creature enters, exile up to one target card from a graveyard. If a creature card was exiled this way, each opponent loses 2 life and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DIREGRAF_SCAVENGER,
        "Diregraf Scavenger",
        "{3}{B}",
        &["Zombie", "Bear"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard()).optional()],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                Effect::when(
                    Condition::Matches {
                        what: Objects::named("exiled"),
                        filter: ObjectFilter::in_zone(FilterZone::Exile).with_type(CardType::Creature),
                    },
                    drain(2),
                ),
            ]),
        )
        .with_text("When this creature enters, exile up to one target card from a graveyard. If a creature card was exiled this way, each opponent loses 2 life and you gain 2 life."),
    )
}
