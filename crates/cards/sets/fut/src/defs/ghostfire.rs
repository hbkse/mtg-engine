use crate::ids::GHOSTFIRE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Ghostfire: Ghostfire is colorless.
// Ghostfire deals 3 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GHOSTFIRE, "Ghostfire", "{2}{R}")
        // Rules 604.3 / 105.2c: a colorless characteristic-defining ability.
        .colorless()
        .spell(vec![TargetSpec::any_target()], Effect::damage(3, 0))
}
