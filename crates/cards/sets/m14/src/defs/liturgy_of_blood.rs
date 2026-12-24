use crate::ids::LITURGY_OF_BLOOD;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::TargetSpec;

// Liturgy of Blood: Destroy target creature. Add {B}{B}{B}.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LITURGY_OF_BLOOD, "Liturgy of Blood", "{3}{B}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Black; 3])),
        ]),
    )
}
