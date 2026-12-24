use crate::helpers::*;
use crate::ids::BLEED_DRY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Bleed Dry: Target creature gets -13/-13 until end of turn. If that creature would die this turn, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BLEED_DRY, "Bleed Dry", "{2}{B}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![exile_instead_of_dying(0), Effect::pump(0, -13, -13)]),
    )
}
