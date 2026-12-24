use crate::ids::TERMINAL_AGONY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Terminal Agony: Destroy target creature.
// Madness {B}{R} (If you discard this card, discard it into exile. When you do, cast it for its madness cost or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TERMINAL_AGONY, "Terminal Agony", "{2}{B}{R}")
        .spell(
            vec![TargetSpec::creature()],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_ability(Ability::madness("{B}{R}"))
}
