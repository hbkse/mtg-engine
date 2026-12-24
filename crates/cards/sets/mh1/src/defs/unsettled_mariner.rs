use crate::helpers::*;
use crate::ids::UNSETTLED_MARINER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::*;

// Unsettled Mariner: Changeling (This card is every creature type.)
// Whenever you or a permanent you control becomes the target of a spell or ability an opponent controls, counter that spell or ability unless its controller pays {1}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(UNSETTLED_MARINER, "Unsettled Mariner", "{W}{U}", &["Shapeshifter"], 2, 2)
    .with_keywords(&[Keyword::Changeling])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::targeted(ObjectFilter::permanent().you_control(), Who::Opponent),
                Trigger::On(
                    EventFilter::new(EventKind::Targeted)
                        .with(EventPredicate::TargetPlayer(Who::You))
                        .by(Who::Opponent),
                ),
            ]),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Triggering,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::counter(Objects::Triggering))),
            },
        )
        .with_text("Whenever you or a permanent you control becomes the target of a spell or ability an opponent controls, counter that spell or ability unless its controller pays {1}."),
    )
}
