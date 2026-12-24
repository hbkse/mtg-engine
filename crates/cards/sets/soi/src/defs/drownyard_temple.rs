use crate::helpers::*;
use crate::ids::DROWNYARD_TEMPLE;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::mana::ManaType;

// Drownyard Temple: {T}: Add {C}.
// {3}: Return this card from your graveyard to the battlefield tapped.
pub fn card() -> CardDefinition {
    CardDefinition::land(DROWNYARD_TEMPLE, "Drownyard Temple")
        .with_ability(mana_ability(
            vec![Cost::Tap],
            Effect::add_mana(ManaType::Colorless),
        ))
        // Rule 113.6: it works from the graveyard.
        .with_ability(graveyard_ability(
            vec![mana("{3}")],
            Effect::PutOntoBattlefield {
                what: Objects::This,
                owner_controls: false,
                tapped: true,
                counters: vec![],
                under: Some(PlayerRef::Controller),
                attached_to: None,
            },
            None,
            "{3}: Return this card from your graveyard to the battlefield tapped.",
        ))
}
