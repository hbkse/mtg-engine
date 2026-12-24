use crate::ids::WIELDING_THE_GREEN_DRAGON;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Wielding the Green Dragon: Target creature gets +4/+4 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        WIELDING_THE_GREEN_DRAGON,
        "Wielding the Green Dragon",
        "{1}{G}",
    )
    .spell(vec![TargetSpec::creature()], Effect::pump(0, 4, 4))
}
