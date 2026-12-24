use crate::helpers::*;
use crate::ids::MAGE_HUNTER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;

// Mage Hunter: Whenever an opponent casts or copies an instant or sorcery spell, they lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MAGE_HUNTER, "Mage Hunter", "{3}{B}", &["Horror"], 3, 4).with_ability(
        Ability::triggered(
            Trigger::casts_or_copies(Who::Opponent, instant_or_sorcery_spell()),
            vec![],
            lose(1, PlayerRef::Triggering),
        )
        .with_text(
            "Whenever an opponent casts or copies an instant or sorcery spell, they lose 1 life.",
        ),
    )
}
