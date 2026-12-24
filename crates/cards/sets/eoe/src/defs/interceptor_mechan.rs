use crate::helpers::*;
use crate::ids::INTERCEPTOR_MECHAN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Interceptor Mechan: Flying
// When this creature enters, return target artifact or creature card from your graveyard to your hand.
// Void — At the beginning of your end step, if a nonland permanent left the battlefield this turn or a spell was warped this turn, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INTERCEPTOR_MECHAN,
        "Interceptor Mechan",
        "{2}{B}{R}",
        &["Robot"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_type(CardType::Artifact)
                    .with_type(CardType::Creature),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When this creature enters, return target artifact or creature card from your graveyard to your hand."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::void(),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Void — At the beginning of your end step, if a nonland permanent left the battlefield this turn or a spell was warped this turn, put a +1/+1 counter on this creature."),
    )
}
