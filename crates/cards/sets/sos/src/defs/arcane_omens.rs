use crate::helpers::*;
use crate::ids::ARCANE_OMENS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Arcane Omens: Converge — Target player discards X cards, where X is the number of colors of mana spent to cast this spell.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ARCANE_OMENS, "Arcane Omens", "{4}{B}").spell(
        vec![TargetSpec::player()],
        Effect::Discard {
            player: PlayerRef::Target(0),
            count: Some(colors_spent()),
        },
    )
}
