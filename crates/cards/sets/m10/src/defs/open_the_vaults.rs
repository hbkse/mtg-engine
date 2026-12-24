use crate::ids::OPEN_THE_VAULTS;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Open the Vaults: Return all artifact and enchantment cards from all graveyards to the battlefield under their owners' control. (Auras with nothing to enchant remain in graveyards.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(OPEN_THE_VAULTS, "Open the Vaults", "{4}{W}{W}").spell(
        vec![],
        // Rules 303.4f, 303.4i: each Aura's owner chooses what it enchants
        // as it enters; one with nothing to enchant stays put.
        Effect::PutOntoBattlefield {
            what: Objects::Matching(
                ObjectFilter::card_in_graveyard()
                    .any_type(&[CardType::Artifact, CardType::Enchantment]),
            ),
            owner_controls: true,
            under: None,
            attached_to: None,
            tapped: false,
            counters: vec![],
        },
    )
}
