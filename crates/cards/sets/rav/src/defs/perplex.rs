use crate::ids::PERPLEX;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Perplex: Counter target spell unless its controller discards their hand.
// Transmute {1}{U}{B} ({1}{U}{B}, Discard this card: Search your library for a card with the same mana value as this card, reveal it, put it into your hand, then shuffle. Transmute only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(PERPLEX, "Perplex", "{1}{U}{B}")
        .spell(
            vec![TargetSpec::spell()],
            // Rules 118.12 / 701.9a: discarding their hand is the cost (an
            // empty hand is discarded too).
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOfTarget(0),
                cost: ResolutionCost::Perform {
                    effect: Box::new(Effect::Discard {
                        player: PlayerRef::ThatPlayer,
                        count: None,
                    }),
                    payable: None,
                },
                then: None,
                otherwise: Some(Box::new(Effect::counter(0))),
            },
        )
        .with_ability(Ability::transmute("{1}{U}{B}"))
}
