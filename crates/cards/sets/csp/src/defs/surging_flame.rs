use crate::ids::SURGING_FLAME;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Surging Flame: Ripple 4 (When you cast this spell, you may reveal the top four cards of your library. You may cast spells with the same name as this spell from among those cards without paying their mana costs. Put the rest on the bottom of your library.)
// Surging Flame deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SURGING_FLAME, "Surging Flame", "{1}{R}")
        .with_ability(Ability::ripple(4))
        .spell(vec![TargetSpec::any_target()], Effect::damage(2, 0))
}
