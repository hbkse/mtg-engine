use crate::ids::LOGIC_KNOT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Logic Knot: Delve (Each card you exile from your graveyard while casting this spell pays for {1}.)
// Counter target spell unless its controller pays {X}.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LOGIC_KNOT, "Logic Knot", "{X}{U}{U}")
        .with_keywords(&[Keyword::Delve])
        .spell(
            vec![TargetSpec::spell()],
            // Rule 118.12: "unless its controller pays".
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOfTarget(0),
                cost: ResolutionCost::ManaAmount {
                    amount: mtg_engine_core::effect::Amount::X,
                },
                then: None,
                otherwise: Some(Box::new(Effect::counter(0))),
            },
        )
}
