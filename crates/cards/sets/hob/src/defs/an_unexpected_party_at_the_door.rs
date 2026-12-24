use crate::helpers::*;
use crate::ids::AN_UNEXPECTED_PARTY_AT_THE_DOOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, EnterChoiceKind};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// An Unexpected Party: As this enchantment enters, choose a creature type.
// Creatures you control of the chosen type get +2/+2.
// // At the Door: Create X 2/2 red Dwarf creature tokens. (Then exile this card. You may cast the enchantment later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        AN_UNEXPECTED_PARTY_AT_THE_DOOR,
        "An Unexpected Party",
        "{2}{W}{W}",
    )
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
    .with_ability(Ability::anthem(creatures_you_control().chosen_type(), 2, 2))
    .with_adventure(
        CardDefinition::sorcery(AN_UNEXPECTED_PARTY_AT_THE_DOOR, "At the Door", "{X}{2}{W}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![],
                Effect::CreateTokens {
                    player: PlayerRef::Controller,
                    token: Box::new(token("hob", token_ids::DWARF_2_2_RED)),
                    count: Amount::X,
                    tapped: false,
                    counters: vec![],
                    attached_to: None,
                },
            ),
    )
}
