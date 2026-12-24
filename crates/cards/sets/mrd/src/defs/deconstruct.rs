use crate::helpers::*;
use crate::ids::DECONSTRUCT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::ManaProduce;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::TargetSpec;

// Deconstruct: Destroy target artifact. Add {G}{G}{G}.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DECONSTRUCT, "Deconstruct", "{2}{G}").spell(
        vec![TargetSpec::object(artifact())],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Green; 3])),
        ]),
    )
}
