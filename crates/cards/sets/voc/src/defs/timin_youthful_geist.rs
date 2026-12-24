use crate::helpers::*;
use crate::ids::TIMIN_YOUTHFUL_GEIST;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Timin, Youthful Geist: Partner with Rhoda, Geist Avenger (When this creature enters, target player may put Rhoda into their hand from their library, then shuffle.)
// Flying
// At the beginning of each combat, tap up to one target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TIMIN_YOUTHFUL_GEIST,
        "Timin, Youthful Geist",
        "{4}{U}",
        &["Spirit"],
        3,
        4,
    )
    .legendary()
    // Rule 702.124j.
    .partner_with("Rhoda, Geist Avenger")
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::Any),
            vec![TargetSpec::creature().optional()],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("At the beginning of each combat, tap up to one target creature."),
    )
}
