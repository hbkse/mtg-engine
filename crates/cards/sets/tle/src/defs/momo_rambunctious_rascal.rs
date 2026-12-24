use crate::ids::MOMO_RAMBUNCTIOUS_RASCAL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Momo, Rambunctious Rascal: Flying (This creature can't be blocked except by creatures with flying or reach.)
// When Momo enters, he deals 4 damage to target tapped creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOMO_RAMBUNCTIOUS_RASCAL,
        "Momo, Rambunctious Rascal",
        "{2}{W}",
        &["Lemur", "Bat", "Ally"],
        1,
        1,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::creature().tapped(true)).opponent_controls()],
            Effect::damage(4, 0),
        )
        .with_text(
            "When Momo enters, he deals 4 damage to target tapped creature an opponent controls.",
        ),
    )
}
