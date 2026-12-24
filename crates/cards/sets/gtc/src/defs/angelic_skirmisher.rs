use crate::helpers::*;
use crate::ids::ANGELIC_SKIRMISHER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::turn::Step;

// Angelic Skirmisher: Flying
// At the beginning of each combat, choose first strike, vigilance, or lifelink. Creatures you control gain that ability until end of turn.
pub fn card() -> CardDefinition {
    let give = |keyword: Keyword| {
        Effect::gain_keyword(Objects::Matching(creatures_you_control()), keyword)
    };
    CardDefinition::creature(
        ANGELIC_SKIRMISHER,
        "Angelic Skirmisher",
        "{4}{W}{W}",
        &["Angel"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::Any),
            vec![],
            Effect::ChoiceOf(vec![
                give(Keyword::FirstStrike),
                give(Keyword::Vigilance),
                give(Keyword::Lifelink),
            ]),
        )
        .with_text("At the beginning of each combat, choose first strike, vigilance, or lifelink. Creatures you control gain that ability until end of turn."),
    )
}
