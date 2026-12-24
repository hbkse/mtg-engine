use crate::helpers::*;
use crate::ids::SCENT_OF_BRINE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Scent of Brine: Reveal any number of blue cards in your hand. Counter target spell unless its controller pays {1} for each card revealed this way.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SCENT_OF_BRINE, "Scent of Brine", "{1}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![
            reveal_any_number(cards_of(Color::Blue)),
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOfTarget(0),
                cost: ResolutionCost::ManaAmount {
                    amount: cards_revealed(),
                },
                then: None,
                otherwise: Some(Box::new(Effect::counter(0))),
            },
        ]),
    )
}
