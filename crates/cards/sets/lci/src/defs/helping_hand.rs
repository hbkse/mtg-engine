use crate::helpers::*;
use crate::ids::HELPING_HAND;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Helping Hand: Return target creature card with mana value 3 or less from your graveyard to the battlefield tapped.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HELPING_HAND, "Helping Hand", "{W}").spell(
        vec![TargetSpec::object(
            creature_card_in_your_graveyard().max_mana_value(3),
        )],
        Effect::PutOntoBattlefield {
            what: Objects::Target(0),
            owner_controls: false,
            tapped: true,
            counters: vec![],
            under: None,
            attached_to: None,
        },
    )
}
