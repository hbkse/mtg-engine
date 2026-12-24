use crate::ids::SCHOOL_DAZE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// School Daze: Choose one —
// • Do Homework — Draw three cards.
// • Fight Crime — Counter target spell. Draw a card.
// (Do Homework and Fight Crime are mode names with no rules meaning.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SCHOOL_DAZE, "School Daze", "{3}{U}{U}").modal(vec![
        (vec![], Effect::draw(3)),
        (
            vec![TargetSpec::spell()],
            Effect::seq(vec![Effect::counter(0), Effect::draw(1)]),
        ),
    ])
}
