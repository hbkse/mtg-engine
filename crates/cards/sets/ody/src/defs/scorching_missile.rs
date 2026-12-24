use crate::ids::SCORCHING_MISSILE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Scorching Missile: Scorching Missile deals 4 damage to target player or planeswalker.
// Flashback {9}{R} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SCORCHING_MISSILE, "Scorching Missile", "{3}{R}")
        .spell(
            vec![TargetSpec::player_or_planeswalker()],
            Effect::damage(4, 0),
        )
        .with_ability(Ability::flashback("{9}{R}"))
}
