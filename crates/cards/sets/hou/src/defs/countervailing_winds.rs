use crate::helpers::*;
use crate::ids::COUNTERVAILING_WINDS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Countervailing Winds: Counter target spell unless its controller pays {1} for each card in your graveyard.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(COUNTERVAILING_WINDS, "Countervailing Winds", "{2}{U}")
        .spell(
            vec![TargetSpec::spell()],
            // Rule 118.12: "unless its controller pays".
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOfTarget(0),
                cost: ResolutionCost::ManaAmount {
                    amount: count(ObjectFilter::card_in_graveyard().you_own()),
                },
                then: None,
                otherwise: Some(Box::new(Effect::counter(0))),
            },
        )
        .with_ability(Ability::cycling("{2}"))
}
