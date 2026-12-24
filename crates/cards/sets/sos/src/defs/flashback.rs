use crate::helpers::*;
use crate::ids::FLASHBACK;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Flashback: Target instant or sorcery card in your graveyard gains flashback until end of turn. The flashback cost is equal to its mana cost. (You may cast that card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(FLASHBACK, "Flashback", "{R}").spell(
        vec![TargetSpec::object(instant_or_sorcery_in_your_graveyard())],
        Effect::GainFlashbackForManaCost {
            what: Objects::Target(0),
        },
    )
}
