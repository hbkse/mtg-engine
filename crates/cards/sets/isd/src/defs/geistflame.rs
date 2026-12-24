use crate::ids::GEISTFLAME;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Geistflame: Geistflame deals 1 damage to any target.
// Flashback {3}{R} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(GEISTFLAME, "Geistflame", "{R}")
        .with_ability(Ability::flashback("{3}{R}"))
        .spell(vec![TargetSpec::any_target()], Effect::damage(1, 0))
}
