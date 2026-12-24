use crate::ids::ALCHEMISTS_GREETING;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Alchemist's Greeting: Alchemist's Greeting deals 4 damage to target creature.
// Madness {1}{R} (If you discard this card, discard it into exile. When you do, cast it for its madness cost or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ALCHEMISTS_GREETING, "Alchemist's Greeting", "{4}{R}")
        .with_ability(Ability::madness("{1}{R}"))
        .spell(vec![TargetSpec::creature()], Effect::damage(4, 0))
}
