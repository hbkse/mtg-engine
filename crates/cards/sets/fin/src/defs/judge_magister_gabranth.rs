use crate::helpers::*;
use crate::ids::JUDGE_MAGISTER_GABRANTH;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Judge Magister Gabranth: Menace (This creature can't be blocked except by two or more creatures.)
// Whenever another creature or artifact you control dies, put a +1/+1 counter on Judge Magister Gabranth.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JUDGE_MAGISTER_GABRANTH,
        "Judge Magister Gabranth",
        "{W}{B}",
        &["Human", "Advisor", "Knight"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Menace])
    .with_ability(
        Ability::triggered(
            Trigger::dies(artifact_or_creature().you_control().other()),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Whenever another creature or artifact you control dies, put a +1/+1 counter on Judge Magister Gabranth."),
    )
}
