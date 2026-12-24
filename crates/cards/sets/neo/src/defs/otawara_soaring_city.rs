use crate::helpers::*;
use crate::ids::OTAWARA_SOARING_CITY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Otawara, Soaring City: {T}: Add {U}.
// Channel — {3}{U}, Discard this card: Return target artifact, creature, enchantment, or planeswalker to its owner's hand. This ability costs {1} less to activate for each legendary creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::land(OTAWARA_SOARING_CITY, "Otawara, Soaring City")
        .legendary()
        .with_ability(Ability::tap_for_mana(ManaType::Blue))
        .with_ability(legendary_channel(
            "{3}{U}",
            vec![TargetSpec::object(ObjectFilter::permanent().any_type(&[
                CardType::Artifact,
                CardType::Creature,
                CardType::Enchantment,
                CardType::Planeswalker,
            ]))],
            Effect::ReturnToHand(Objects::Target(0)),
            "Channel — {3}{U}, Discard this card: Return target artifact, creature, enchantment, or planeswalker to its owner's hand. This ability costs {1} less to activate for each legendary creature you control.",
        ))
}
