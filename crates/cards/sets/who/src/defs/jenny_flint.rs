use crate::helpers::*;
use crate::ids::JENNY_FLINT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Jenny Flint: Partner with Madame Vastra (When this creature enters, target player may put Madame Vastra into their hand from their library, then shuffle.)
// First strike
// Training (Whenever this creature attacks with another creature with greater power, put a +1/+1 counter on this creature.)
// Whenever you sacrifice a Clue or Food, put a +1/+1 counter on another target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JENNY_FLINT,
        "Jenny Flint",
        "{1}{U}{R}",
        &["Human", "Detective"],
        2,
        2,
    )
    .legendary()
    .partner_with("Madame Vastra")
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(Ability::training())
    .with_ability(
        Ability::triggered(
            Trigger::sacrificed(ObjectFilter::permanent().you_control().any_of(vec![
                ObjectFilter::permanent().subtype("Clue"),
                ObjectFilter::permanent().subtype("Food"),
            ])),
            vec![TargetSpec::object(creatures_you_control().other())],
            plus_counter(0),
        )
        .with_text("Whenever you sacrifice a Clue or Food, put a +1/+1 counter on another target creature you control."),
    )
}
