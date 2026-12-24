use crate::ids::FIERY_TEMPER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Fiery Temper: Fiery Temper deals 3 damage to any target.
// Madness {R} (If you discard this card, discard it into exile. When you do, cast it for its madness cost or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(FIERY_TEMPER, "Fiery Temper", "{1}{R}{R}")
        .with_ability(Ability::madness("{R}"))
        .spell(vec![TargetSpec::any_target()], Effect::damage(3, 0))
}
