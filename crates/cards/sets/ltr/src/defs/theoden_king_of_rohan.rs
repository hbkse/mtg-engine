use crate::ids::THEODEN_KING_OF_ROHAN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Théoden, King of Rohan: Whenever Théoden or another Human you control enters, target creature gains double strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THEODEN_KING_OF_ROHAN,
        "Théoden, King of Rohan",
        "{1}{R}{W}",
        &["Human", "Noble"],
        2,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            // Théoden itself triggers it whatever its creature types.
            Trigger::enters(ObjectFilter::permanent().you_control().any_of(vec![
                ObjectFilter::attached_self(),
                ObjectFilter::permanent().subtype("Human"),
            ])),
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::DoubleStrike),
        )
        .with_text("Whenever Théoden or another Human you control enters, target creature gains double strike until end of turn."),
    )
}
