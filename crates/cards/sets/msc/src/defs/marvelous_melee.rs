use crate::ids::MARVELOUS_MELEE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Marvelous Melee: Marvelous Melee deals 6 damage to target creature.
// Basic landcycling {2} ({2}, Discard this card: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(MARVELOUS_MELEE, "Marvelous Melee", "{4}{R}")
        .spell(vec![TargetSpec::creature()], Effect::damage(6, 0))
        .with_ability(Ability::typecycling("Basic land", "{2}"))
}
