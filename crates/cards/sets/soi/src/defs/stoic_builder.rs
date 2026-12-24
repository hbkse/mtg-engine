use crate::ids::STOIC_BUILDER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Stoic Builder: When this creature enters, you may return target land card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(STOIC_BUILDER, "Stoic Builder", "{2}{G}", &["Human"], 2, 3)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .with_type(CardType::Land),
                )],
                Effect::Optional {
                    effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
                },
            )
            .with_text("When this creature enters, you may return target land card from your graveyard to your hand."),
        )
}
