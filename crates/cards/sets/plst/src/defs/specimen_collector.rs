use crate::helpers::{token, token_copy};
use crate::ids::SPECIMEN_COLLECTOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Specimen Collector: When this creature enters, create a 1/1 green Squirrel creature token and a 0/3 blue Crab creature token.
// When this creature dies, create a token that's a copy of target token you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPECIMEN_COLLECTOR,
        "Specimen Collector",
        "{4}{U}",
        &["Vedalken", "Wizard"],
        2,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::create_together(vec![
            Effect::create_tokens(token("mh2", token_ids::SQUIRREL), 1),
            Effect::create_tokens(token("mh2", token_ids::CRAB), 1),
        ]))
        .with_text("When this creature enters, create a 1/1 green Squirrel creature token and a 0/3 blue Crab creature token."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached_self()),
            vec![TargetSpec::object(
                ObjectFilter::permanent().token(true).you_control(),
            )],
            token_copy(Objects::Target(0), Default::default()),
        )
        .with_text("When this creature dies, create a token that's a copy of target token you control."),
    )
}
