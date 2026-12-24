use crate::ids::THUNDERBOLT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Thunderbolt: Choose one —
// • Thunderbolt deals 3 damage to target player or planeswalker.
// • Thunderbolt deals 4 damage to target creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::instant(THUNDERBOLT, "Thunderbolt", "{1}{R}").modal(vec![
        (
            vec![TargetSpec::player_or_planeswalker()],
            Effect::damage(3, 0),
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::creature().with_keyword(Keyword::Flying),
            )],
            Effect::damage(4, 0),
        ),
    ])
}
