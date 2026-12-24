use crate::helpers::*;
use crate::ids::FANGED_FLAMES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Fanged Flames: Devoid (This card has no color.)
// Fanged Flames deals 4 damage to target creature or planeswalker. If that creature or planeswalker would die this turn, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FANGED_FLAMES, "Fanged Flames", "{1}{R}")
        .devoid()
        .spell(
            vec![TargetSpec::object(creature_or_planeswalker())],
            Effect::seq(vec![Effect::damage(4, 0), exile_instead_of_dying(0)]),
        )
}
