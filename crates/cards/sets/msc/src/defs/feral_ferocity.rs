use crate::ids::FERAL_FEROCITY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Feral Ferocity: Target creature gets +4/+4 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FERAL_FEROCITY, "Feral Ferocity", "{1}{G}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, 4, 4))
}
