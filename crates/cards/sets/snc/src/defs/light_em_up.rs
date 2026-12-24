use crate::ids::LIGHT_EM_UP;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Light 'Em Up: Casualty 2 (As you cast this spell, you may sacrifice a creature with power 2 or greater. When you do, copy this spell and you may choose a new target for the copy.)
// Light 'Em Up deals 2 damage to target creature or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LIGHT_EM_UP, "Light 'Em Up", "{1}{R}")
        .with_ability(Ability::casualty(2))
        .spell(
            vec![TargetSpec::creature_or_planeswalker()],
            Effect::damage(2, 0),
        )
}
