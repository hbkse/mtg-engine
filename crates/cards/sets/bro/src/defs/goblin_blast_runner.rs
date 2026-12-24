use crate::ids::GOBLIN_BLAST_RUNNER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Goblin Blast-Runner: This creature gets +2/+0 and has menace as long as you sacrificed a permanent this turn.
pub fn card() -> CardDefinition {
    let sacrificed =
        || Condition::happened_this_turn(EventFilter::new(EventKind::Sacrificed).by(Who::You));
    CardDefinition::creature(
        GOBLIN_BLAST_RUNNER,
        "Goblin Blast-Runner",
        "{R}",
        &["Goblin"],
        1,
        2,
    )
    .with_ability(Ability::as_long_as(
        sacrificed(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(0),
        },
    ))
    .with_ability(Ability::as_long_as(
        sacrificed(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Menace)),
        },
    ))
}
