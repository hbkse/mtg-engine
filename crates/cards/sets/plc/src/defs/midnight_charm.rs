use crate::ids::MIDNIGHT_CHARM;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Midnight Charm: Choose one —
// • Midnight Charm deals 1 damage to target creature and you gain 1 life.
// • Target creature gains first strike until end of turn.
// • Tap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MIDNIGHT_CHARM, "Midnight Charm", "{B}").modal(vec![
        (
            vec![TargetSpec::creature()],
            Effect::seq(vec![Effect::damage(1, 0), Effect::gain_life(1)]),
        ),
        (
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::FirstStrike),
        ),
        (
            vec![TargetSpec::creature()],
            Effect::Tap(Objects::Target(0)),
        ),
    ])
}
