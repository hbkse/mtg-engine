use crate::helpers::*;
use crate::ids::CRUEL_GRIMNARCH;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};
use mtg_engine_core::target::ControllerFilter;
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Cruel Grimnarch: Deathtouch
// When this creature enters, each opponent discards a card. For each opponent who can't, you gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRUEL_GRIMNARCH,
        "Cruel Grimnarch",
        "{5}{B}",
        &["Phyrexian", "Cleric"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::when_enters(Effect::ForEachPlayer {
            players: PlayerRef::EachOpponent,
            effect: Box::new(Effect::if_else(
                Condition::AmountAtLeast {
                    amount: count(
                        ObjectFilter::card_in_hand()
                            .with(Predicate::Owner(ControllerFilter::ThatPlayer)),
                    ),
                    n: 1,
                },
                discard_for(1, PlayerRef::ThatPlayer),
                Effect::gain_life(4),
            )),
        })
        .with_text("When this creature enters, each opponent discards a card. For each opponent who can't, you gain 4 life."),
    )
}
