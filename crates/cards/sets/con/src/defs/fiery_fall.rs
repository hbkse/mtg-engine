use crate::ids::FIERY_FALL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Fiery Fall: Fiery Fall deals 5 damage to target creature.
// Basic landcycling {1}{R} ({1}{R}, Discard this card: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(FIERY_FALL, "Fiery Fall", "{5}{R}")
        .spell(vec![TargetSpec::creature()], Effect::damage(5, 0))
        .with_ability(Ability::typecycling("Basic land", "{1}{R}"))
}
