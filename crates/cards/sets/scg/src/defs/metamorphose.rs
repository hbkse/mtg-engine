use crate::ids::METAMORPHOSE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Metamorphose: Put target permanent an opponent controls on top of its owner's library. That opponent may put an artifact, creature, enchantment, or land card from their hand onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::instant(METAMORPHOSE, "Metamorphose", "{1}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().opponent_controls(),
        )],
        Effect::seq(vec![
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Top,
            },
            Effect::ChooseCards {
                chooser: PlayerRef::ControllerOfTarget(0),
                from: CardSource::HandOf(PlayerRef::ControllerOfTarget(0)),
                filter: ObjectFilter::card_in_hand().any_type(&[
                    CardType::Artifact,
                    CardType::Creature,
                    CardType::Enchantment,
                    CardType::Land,
                ]),
                min: 0,
                max: 1,
                destination: CardDestination::Battlefield,
                rest: RestDestination::Stay,
                together: vec![],
            },
        ]),
    )
}
