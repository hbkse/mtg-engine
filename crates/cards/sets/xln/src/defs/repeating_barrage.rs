use crate::helpers::*;
use crate::ids::REPEATING_BARRAGE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Repeating Barrage: Repeating Barrage deals 3 damage to any target.
// Raid — {3}{R}{R}: Return this card from your graveyard to your hand. Activate only if you attacked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(REPEATING_BARRAGE, "Repeating Barrage", "{1}{R}{R}")
        .with_ability(graveyard_ability(
            vec![mana("{3}{R}{R}")],
            Effect::ReturnToHand(Objects::This),
            Some(Condition::you_attacked_this_turn()),
            "Raid — {3}{R}{R}: Return this card from your graveyard to your hand. Activate only if you attacked this turn.",
        ))
        .spell(vec![TargetSpec::any_target()], Effect::damage(3, 0))
}
