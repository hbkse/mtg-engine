use crate::helpers::*;
use crate::ids::DEFIBRILLATING_CURRENT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Defibrillating Current: Defibrillating Current deals 4 damage to target creature or planeswalker and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        DEFIBRILLATING_CURRENT,
        "Defibrillating Current",
        "{2/R}{2/W}{2/B}",
    )
    .spell(
        vec![TargetSpec::object(creature_or_planeswalker())],
        Effect::seq(vec![Effect::damage(4, 0), Effect::gain_life(2)]),
    )
}
