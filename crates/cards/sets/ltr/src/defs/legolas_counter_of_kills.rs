use crate::helpers::*;
use crate::ids::LEGOLAS_COUNTER_OF_KILLS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Legolas, Counter of Kills: Reach
// Whenever you scry, if Legolas is tapped, you may untap it. Do this only once each turn.
// Whenever a creature an opponent controls dies, put a +1/+1 counter on Legolas.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEGOLAS_COUNTER_OF_KILLS,
        "Legolas, Counter of Kills",
        "{2}{G}{U}",
        &["Elf", "Archer"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::triggered_if(
            Trigger::scries(Who::You),
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::attached_self().tapped(true),
            },
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::DoneOnceThisTurn,
                    Effect::Untap(Objects::This),
                ])),
            },
        )
        // Rule 603.2h: it doesn't trigger once it was untapped this turn.
        .do_only_once_each_turn()
        .with_text("Whenever you scry, if Legolas is tapped, you may untap it. Do this only once each turn."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(opponents_creature()),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Whenever a creature an opponent controls dies, put a +1/+1 counter on Legolas."),
    )
}
