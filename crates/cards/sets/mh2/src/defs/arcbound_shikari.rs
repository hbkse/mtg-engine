use crate::helpers::{creatures_you_control, plus_one_counter_on};
use crate::ids::ARCBOUND_SHIKARI;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::Predicate;

// Arcbound Shikari: First strike
// When this creature enters, put a +1/+1 counter on each other artifact creature you control.
// Modular 2 (This creature enters with two +1/+1 counters on it. When it dies, you may put its +1/+1 counters on target artifact creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ARCBOUND_SHIKARI, "Arcbound Shikari", "{1}{R}{W}", &["Cat", "Soldier"], 0, 0)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::FirstStrike])
        .with_ability(
            Ability::when_enters(plus_one_counter_on(Objects::Matching(
                creatures_you_control().other().with(Predicate::Type(vec![CardType::Artifact])),
            )))
            .with_text("When this creature enters, put a +1/+1 counter on each other artifact creature you control."),
        )
        .modular(2)
}
