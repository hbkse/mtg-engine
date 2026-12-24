use crate::helpers::*;
use crate::ids::MIGHTY_MUTANIMALS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Mighty Mutanimals: When this creature enters, create a 2/2 red Mutant creature token.
// Alliance — Whenever another creature you control enters, put a +1/+1 counter on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MIGHTY_MUTANIMALS,
        "Mighty Mutanimals",
        "{2}{W}{W}",
        &["Mutant", "Rebel"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::create_tokens(token("tmt", token_ids::MUTANT_2_2_RED), 1),
        )
        .with_text("When this creature enters, create a 2/2 red Mutant creature token."),
    )
    .with_ability(
        Ability::triggered(
            another_creature_enters(),
            vec![TargetSpec::creature().you_control()],
            plus_counter(0),
        )
        .with_text("Alliance — Whenever another creature you control enters, put a +1/+1 counter on target creature you control."),
    )
}
