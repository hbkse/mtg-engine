use crate::helpers::*;
use crate::ids::CHARGING_CINDERHORN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::turn::Step;

// Charging Cinderhorn: Haste
// At the beginning of each player's end step, if no creatures attacked this turn, put a fury counter on this creature. Then this creature deals damage equal to the number of fury counters on it to that player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHARGING_CINDERHORN,
        "Charging Cinderhorn",
        "{3}{R}",
        &["Elemental", "Ox"],
        4,
        2,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::Any),
            // Rule 603.4: "if no creatures attacked this turn" (508.1).
            Condition::Not(Box::new(Condition::happened_this_turn(
                EventFilter::attacked(Who::Any),
            ))),
            vec![],
            Effect::seq(vec![
                put_counters(Objects::This, named("fury"), 1),
                // Rule 608.2h: as it last existed, if it's gone.
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Triggering),
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(named("fury")),
                    },
                },
            ]),
        )
        .with_text(
            "At the beginning of each player's end step, if no creatures attacked this turn, put a fury counter on this creature. Then this creature deals damage equal to the number of fury counters on it to that player.",
        ),
    )
}
