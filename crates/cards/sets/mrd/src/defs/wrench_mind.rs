use crate::helpers::*;
use crate::ids::WRENCH_MIND;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::ResolutionCost;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Wrench Mind: Target player discards two cards unless they discard an artifact card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WRENCH_MIND, "Wrench Mind", "{B}{B}").spell(
        vec![TargetSpec::player()],
        Effect::PayOrElse {
            payer: PlayerRef::Target(0),
            cost: ResolutionCost::DiscardMatching {
                filter: ObjectFilter::card_in_hand().with_type(CardType::Artifact),
            },
            then: None,
            otherwise: Some(Box::new(discard_for(2, PlayerRef::Target(0)))),
        },
    )
}
