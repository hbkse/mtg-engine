use crate::ids::HAMLET_GLUTTON;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword::Trample;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Hamlet Glutton: Bargain (You may sacrifice an artifact, enchantment, or token as you cast this spell.)
// This spell costs {2} less to cast if it's bargained.
// Trample
// When this creature enters, you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAMLET_GLUTTON,
        "Hamlet Glutton",
        "{5}{G}{G}",
        &["Giant"],
        6,
        6,
    )
    .with_ability(Ability::bargain())
    .with_ability(Ability::CostsLess {
        amount: 2,
        per: None,
        condition: Some(Condition::bargained()),
    })
    .with_keywords(&[Trample])
    .with_ability(
        Ability::when_enters(Effect::gain_life(3))
            .with_text("When this creature enters, you gain 3 life."),
    )
}
