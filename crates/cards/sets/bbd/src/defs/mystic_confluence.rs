use crate::ids::MYSTIC_CONFLUENCE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::TargetSpec;

// Mystic Confluence: Choose three. You may choose the same mode more than once.
// • Counter target spell unless its controller pays {3}.
// • Return target creature to its owner's hand.
// • Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MYSTIC_CONFLUENCE, "Mystic Confluence", "{3}{U}{U}").modal_choose(
        3,
        true,
        vec![
            (
                vec![TargetSpec::spell()],
                Effect::PayOrElse {
                    payer: PlayerRef::ControllerOfTarget(0),
                    cost: ResolutionCost::Mana {
                        mana: ManaCost::parse("{3}").unwrap(),
                        life: 0,
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::counter(0))),
                },
            ),
            (
                vec![TargetSpec::creature()],
                Effect::ReturnToHand(Objects::Target(0)),
            ),
            (vec![], Effect::draw(1)),
        ],
    )
}
