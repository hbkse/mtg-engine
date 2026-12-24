use crate::ids::ELECTROS_BOLT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Electro's Bolt: Electro's Bolt deals 4 damage to target creature.
// Mayhem {1}{R} (You may cast this card from your graveyard for {1}{R} if you discarded it this turn. Timing rules still apply.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ELECTROS_BOLT, "Electro's Bolt", "{2}{R}")
        .spell(vec![TargetSpec::creature()], Effect::damage(4, 0))
        .with_ability(Ability::mayhem("{1}{R}"))
}
