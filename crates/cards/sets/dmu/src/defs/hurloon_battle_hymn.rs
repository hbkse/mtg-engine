use crate::ids::HURLOON_BATTLE_HYMN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::TargetSpec;

// Hurloon Battle Hymn: Kicker {W} (You may pay an additional {W} as you cast this spell.)
// Hurloon Battle Hymn deals 4 damage to target creature or planeswalker. If this spell was kicked, you gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HURLOON_BATTLE_HYMN, "Hurloon Battle Hymn", "{2}{R}")
        .with_ability(Ability::kicker("{W}"))
        .spell(
            vec![TargetSpec::creature_or_planeswalker()],
            Effect::seq(vec![
                Effect::damage(4, 0),
                Effect::when(Condition::Kicked, Effect::gain_life(4)),
            ]),
        )
}
