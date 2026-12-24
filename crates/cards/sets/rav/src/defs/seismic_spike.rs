use crate::ids::SEISMIC_SPIKE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Seismic Spike: Destroy target land. Add {R}{R}.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SEISMIC_SPIKE, "Seismic Spike", "{2}{R}{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Land),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Red, ManaType::Red])),
        ]),
    )
}
