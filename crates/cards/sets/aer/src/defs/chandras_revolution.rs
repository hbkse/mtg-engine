use crate::ids::CHANDRAS_REVOLUTION;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Chandra's Revolution: Chandra's Revolution deals 4 damage to target creature. Tap target land. That land doesn't untap during its controller's next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CHANDRAS_REVOLUTION, "Chandra's Revolution", "{3}{R}").spell(
        vec![
            TargetSpec::creature(),
            TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Land)).separate_word(),
        ],
        Effect::seq(vec![
            Effect::damage(4, 0),
            Effect::Tap(Objects::Target(1)),
            Effect::doesnt_untap_during_next_untap_step(Objects::Target(1), None),
        ]),
    )
}
