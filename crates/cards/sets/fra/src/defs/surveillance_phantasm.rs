use crate::helpers::*;
use crate::ids::SURVEILLANCE_PHANTASM;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Surveillance Phantasm: Defender, flying, vigilance As long as you've scried or surveilled this turn, this creature can attack as though it didn't have defender. {3}{U}: Surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SURVEILLANCE_PHANTASM,
        "Surveillance Phantasm",
        "{1}{U}",
        &["Bird", "Illusion"],
        2,
        3,
    )
    .with_keywords(&[Defender, Flying, Vigilance])
    .with_ability(Ability::as_long_as(
        // "Scried or surveilled": not (neither).
        Condition::Not(Box::new(Condition::All(vec![
            Condition::Not(Box::new(Condition::you_scried_this_turn())),
            Condition::Not(Box::new(Condition::you_surveilled_this_turn())),
        ]))),
        StaticAbility::AttackAsThoughNoDefender {
            filter: ObjectFilter::attached_self(),
        },
    ))
    .with_ability(
        Ability::activated(vec![mana("{3}{U}")], vec![], Effect::surveil(1))
            .with_text("{3}{U}: Surveil 1."),
    )
}
