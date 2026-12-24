use crate::helpers::*;
use crate::ids::STING_THE_GLINTING_DAGGER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate};
use mtg_engine_core::turn::Step;

// Sting, the Glinting Dagger: Equipped creature gets +1/+1 and has haste.
// At the beginning of each combat, untap equipped creature.
// Equipped creature has first strike as long as it's blocking or blocked by a Goblin or Orc.
// Equip {2}
pub fn card() -> CardDefinition {
    let goblin_or_orc =
        || ObjectFilter::creature().with(Predicate::Subtype(strings(&["Goblin", "Orc"])));
    CardDefinition::equipment(
        STING_THE_GLINTING_DAGGER,
        "Sting, the Glinting Dagger",
        "{2}",
        "{2}",
    )
    .legendary()
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Haste))
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::Any),
            vec![],
            Effect::Untap(Objects::Attached),
        )
        .with_text("At the beginning of each combat, untap equipped creature."),
    )
    .with_ability(Ability::grant(
        ObjectFilter::attached().any_of(vec![
            ObjectFilter::permanent().blocking(goblin_or_orc()),
            ObjectFilter::permanent().being_blocked_by(goblin_or_orc()),
        ]),
        Keyword::FirstStrike,
    ))
}
