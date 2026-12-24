use crate::ids::SYLVAN_SHEPHERD;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Sylvan Shepherd: Vigilance
// Whenever this creature attacks, roll a d20.
// 1—9 | You gain 1 life.
// 10—19 | You gain 2 life.
// 20 | You gain 5 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SYLVAN_SHEPHERD,
        "Sylvan Shepherd",
        "{2}{G}",
        &["Human", "Druid"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Vigilance])
    // Rules 706.1 / 706.3a.
    .with_ability(
        Ability::when_attacks(Effect::roll_die(
            20,
            vec![
                (1, 9, Effect::gain_life(1)),
                (10, 19, Effect::gain_life(2)),
                (20, 20, Effect::gain_life(5)),
            ],
        ))
        .with_text("Whenever this creature attacks, roll a d20."),
    )
}
