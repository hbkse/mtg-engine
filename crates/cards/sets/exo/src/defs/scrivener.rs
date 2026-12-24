use crate::ids::SCRIVENER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Scrivener: When this creature enters, you may return target instant card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SCRIVENER, "Scrivener", "{4}{U}", &["Human", "Wizard"], 2, 2)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .with_type(CardType::Instant)
                        .you_control(),
                )],
                Effect::Optional {
                    effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
                },
            )
            .with_text("When this creature enters, you may return target instant card from your graveyard to your hand."),
        )
}
