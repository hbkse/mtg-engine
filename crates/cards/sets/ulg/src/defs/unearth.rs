use crate::helpers::*;
use crate::ids::UNEARTH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Unearth: Return target creature card with mana value 3 or less from your graveyard to the battlefield.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(UNEARTH, "Unearth", "{B}")
        .with_ability(Ability::cycling("{2}"))
        .spell(
            vec![TargetSpec::object(
                creature_card_in_your_graveyard().max_mana_value(3),
            )],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        )
}
