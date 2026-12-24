use crate::ids::DRAIN_THE_WELL;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Drain the Well: Destroy target land. You gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DRAIN_THE_WELL, "Drain the Well", "{2}{B/G}{B/G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Land),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::gain_life(2),
        ]),
    )
}
