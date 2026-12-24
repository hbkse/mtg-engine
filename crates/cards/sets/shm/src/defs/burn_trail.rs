use crate::ids::BURN_TRAIL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Burn Trail: Burn Trail deals 3 damage to any target.
// Conspire (As you cast this spell, you may tap two untapped creatures you control that share a color with it. When you do, copy it and you may choose a new target for the copy.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BURN_TRAIL, "Burn Trail", "{3}{R}")
        .with_ability(Ability::conspire())
        .spell(vec![TargetSpec::any_target()], Effect::damage(3, 0))
}
