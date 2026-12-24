use crate::helpers::*;
use crate::ids::MARDU_SKULLHUNTER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mardu Skullhunter: This creature enters tapped.
// Raid — When this creature enters, if you attacked this turn, target opponent discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARDU_SKULLHUNTER,
        "Mardu Skullhunter",
        "{1}{B}",
        &["Human", "Warrior"],
        2,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::EntersTapped {
        filter: ObjectFilter::attached_self(),
    }))
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::you_attacked_this_turn(),
            vec![TargetSpec::opponent()],
            discard_for(1, PlayerRef::Target(0)),
        )
        .with_text("Raid — When this creature enters, if you attacked this turn, target opponent discards a card."),
    )
}
