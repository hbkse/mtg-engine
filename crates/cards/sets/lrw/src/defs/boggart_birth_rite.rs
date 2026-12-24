use crate::ids::BOGGART_BIRTH_RITE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Boggart Birth Rite: Return target Goblin card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BOGGART_BIRTH_RITE, "Boggart Birth Rite", "{B}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Goblin"])
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .subtype("Goblin")
                    .you_own(),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
}
