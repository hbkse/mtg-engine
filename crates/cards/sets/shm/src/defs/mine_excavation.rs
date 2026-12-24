use crate::ids::MINE_EXCAVATION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mine Excavation: Return target artifact or enchantment card from a graveyard to its owner's hand.
// Conspire (As you cast this spell, you may tap two untapped creatures you control that share a color with it. When you do, copy it and you may choose a new target for the copy.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MINE_EXCAVATION, "Mine Excavation", "{1}{W}")
        .with_ability(Ability::conspire())
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .any_type(&[CardType::Artifact, CardType::Enchantment]),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
}
