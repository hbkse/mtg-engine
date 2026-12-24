use crate::helpers::*;
use crate::ids::TURN_TO_DUST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::TargetSpec;

// Turn to Dust: Destroy target Equipment. Add {G}.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TURN_TO_DUST, "Turn to Dust", "{G}").spell(
        vec![TargetSpec::object(equipment())],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::add_mana(ManaType::Green),
        ]),
    )
}
