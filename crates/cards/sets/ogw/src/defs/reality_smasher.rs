use crate::ids::REALITY_SMASHER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef, ResolutionCost, That};
use mtg_engine_core::target::ObjectFilter;

// Reality Smasher: Trample, haste
// Whenever this creature becomes the target of a spell an opponent controls, counter that spell unless its controller discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(REALITY_SMASHER, "Reality Smasher", "{4}{C}", &["Eldrazi"], 5, 5)
        .with_keywords(&[Keyword::Trample, Keyword::Haste])
        .with_ability(
            Ability::triggered(
                Trigger::targeted(ObjectFilter::attached_self(), Who::Opponent),
                vec![],
                // Only a spell counts.
                Effect::when(
                    Condition::Matches {
                        what: Objects::Triggering,
                        filter: ObjectFilter::spell(),
                    },
                    Effect::PayOrElse {
                        payer: PlayerRef::ControllerOf(That::Triggering),
                        cost: ResolutionCost::Discard { count: 1 },
                        then: None,
                        otherwise: Some(Box::new(Effect::counter(Objects::Triggering))),
                    },
                ),
            )
            .with_text("Whenever this creature becomes the target of a spell an opponent controls, counter that spell unless its controller discards a card."),
        )
}
