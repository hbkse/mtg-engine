use crate::helpers::*;
use crate::ids::MALAMET_VETERAN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::{FilterZone, TargetSpec};

// Malamet Veteran: Trample
// Descend 4 — Whenever this creature attacks, if there are four or more permanent cards in your graveyard, put a +1/+1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MALAMET_VETERAN,
        "Malamet Veteran",
        "{4}{G}",
        &["Cat", "Warrior"],
        5,
        4,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_attacks(),
            Condition::AmountAtLeast {
                amount: count(permanent_card(FilterZone::Graveyard).you_control()),
                n: 4,
            },
            vec![TargetSpec::creature()],
            plus_one_counter(Objects::Target(0)),
        )
        .with_text("Descend 4 — Whenever this creature attacks, if there are four or more permanent cards in your graveyard, put a +1/+1 counter on target creature."),
    )
}
