use crate::ids::BRINEBARROW_INTRUDER;
use mtg_engine_core::ability::{Ability, Keyword::Flash, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Brinebarrow Intruder: Flash
// When this creature enters, target creature an opponent controls gets -2/-0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRINEBARROW_INTRUDER,
        "Brinebarrow Intruder",
        "{U}",
        &["Human", "Rogue"],
        1,
        2,
    )
    .with_keywords(&[Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::creature().opponent_controls())],
            Effect::pump(0, -2, 0),
        )
        .with_text("When this creature enters, target creature an opponent controls gets -2/-0 until end of turn."),
    )
}
