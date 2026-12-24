use crate::helpers::*;
use crate::ids::REPAIR_AND_RECHARGE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Repair and Recharge: Return target artifact, enchantment, or planeswalker card from your graveyard to the battlefield. Create a tapped Powerstone token. (It's an artifact with "{T}: Add {C}. This mana can't be spent to cast a nonartifact spell.")
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(REPAIR_AND_RECHARGE, "Repair and Recharge", "{3}{W}{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard().you_own().any_type(&[
                CardType::Artifact,
                CardType::Enchantment,
                CardType::Planeswalker,
            ]),
        )],
        Effect::seq(vec![
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                tapped: false,
                counters: vec![],
                under: None,
                attached_to: None,
            },
            create_powerstones(1),
        ]),
    )
}
