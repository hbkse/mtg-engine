use crate::helpers::*;
use crate::ids::PAROXYSM;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};
use mtg_engine_core::turn::Step;

// Paroxysm: Enchant creature
// At the beginning of the upkeep of enchanted creature's controller, that player reveals the top card of their library. If that card is a land card, destroy that creature. Otherwise, it gets +3/+3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::aura(PAROXYSM, "Paroxysm", "{1}{R}", ObjectFilter::creature()).with_ability(
        Ability::triggered(
            Trigger::step_begins_of(Step::Upkeep, PlayerRef::ControllerOfAttached),
            vec![],
            Effect::seq(vec![
                Effect::Reveal(Objects::TopOfLibrary {
                    of: PlayerRef::Triggering,
                    count: Box::new(Amount::Fixed(1)),
                })
                .named("revealed"),
                Effect::if_else(
                    Condition::Matches {
                        what: Objects::named("revealed"),
                        filter: ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Land),
                    },
                    Effect::Destroy(Objects::Attached),
                    Effect::Pump {
                        what: Objects::Attached,
                        power: Amount::Fixed(3),
                        toughness: Amount::Fixed(3),
                    },
                ),
            ]),
        )
        .with_text("At the beginning of the upkeep of enchanted creature's controller, that player reveals the top card of their library. If that card is a land card, destroy that creature. Otherwise, it gets +3/+3 until end of turn."),
    )
}
