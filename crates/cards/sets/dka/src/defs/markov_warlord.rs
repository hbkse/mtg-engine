use crate::ids::MARKOV_WARLORD;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Markov Warlord: Haste (This creature can attack and {T} as soon as it comes under your control.)
// When this creature enters, up to two target creatures can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARKOV_WARLORD,
        "Markov Warlord",
        "{5}{R}",
        &["Vampire", "Warrior"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
            Effect::restrict(Objects::EachTarget, Restriction::CantBlock),
        )
        .with_text("When this creature enters, up to two target creatures can't block this turn."),
    )
}
