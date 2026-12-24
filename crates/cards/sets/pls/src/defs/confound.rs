use crate::ids::CONFOUND;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Confound: Counter target spell that targets a creature.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CONFOUND, "Confound", "{1}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::spell().targeting(ObjectFilter::creature()),
        )],
        Effect::seq(vec![Effect::counter(0), Effect::draw(1)]),
    )
}
