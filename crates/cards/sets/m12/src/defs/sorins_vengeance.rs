use crate::ids::SORINS_VENGEANCE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Sorin's Vengeance: Sorin's Vengeance deals 10 damage to target player or planeswalker and you gain 10 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SORINS_VENGEANCE, "Sorin's Vengeance", "{4}{B}{B}{B}").spell(
        vec![TargetSpec::player_or_planeswalker()],
        Effect::seq(vec![Effect::damage(10, 0), Effect::gain_life(10)]),
    )
}
