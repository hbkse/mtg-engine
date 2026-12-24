use crate::helpers::*;
use crate::ids::THWART_THE_GRAVE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Thwart the Grave: This spell costs {1} less to cast for each creature in your party.
// Return target creature card and up to one target Cleric, Rogue, Warrior, or Wizard creature card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    let party_member = creature_card_in_your_graveyard().any_of(vec![
        creature_card_in_your_graveyard().subtype("Cleric"),
        creature_card_in_your_graveyard().subtype("Rogue"),
        creature_card_in_your_graveyard().subtype("Warrior"),
        creature_card_in_your_graveyard().subtype("Wizard"),
    ]);
    CardDefinition::sorcery(THWART_THE_GRAVE, "Thwart the Grave", "{4}{B}{B}")
        .with_ability(Ability::CostsLessBy(party_size()))
        .spell(
            vec![
                TargetSpec::object(creature_card_in_your_graveyard()),
                TargetSpec::object(party_member).optional().separate_word(),
            ],
            Effect::PutOntoBattlefield {
                what: Objects::EachTarget,
                owner_controls: false,
                tapped: false,
                counters: vec![],
                under: None,
                attached_to: None,
            },
        )
}
