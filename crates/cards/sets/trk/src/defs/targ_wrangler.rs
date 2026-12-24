use crate::helpers::*;
use crate::ids::TARG_WRANGLER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Targ Wrangler: Menace (This creature can't be blocked except by two or more creatures.)
// At the beginning of your end step, if this creature attacked this turn, sacrifice a nonland permanent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TARG_WRANGLER,
        "Targ Wrangler",
        "{2}{R}",
        &["Klingon", "Warrior"],
        5,
        3,
    )
    .with_keywords(&[Menace])
    .with_ability(
        // Rule 603.4: an intervening "if" clause.
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::happened_this_turn(
                EventFilter::new(EventKind::Attacked).object(ObjectFilter::attached_self()),
            ),
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::Controller,
                filter: nonland_permanent(),
                count: Amount::Fixed(1),
            },
        )
        .with_text("At the beginning of your end step, if this creature attacked this turn, sacrifice a nonland permanent."),
    )
}
