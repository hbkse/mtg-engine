use crate::ids::ANARCHIST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Anarchist: When this creature enters, you may return target sorcery card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ANARCHIST, "Anarchist", "{4}{R}", &["Human", "Wizard"], 2, 2)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .with_type(Sorcery)
                        .you_control(),
                )],
                Effect::Optional {
                    effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
                },
            )
            .with_text("When this creature enters, you may return target sorcery card from your graveyard to your hand."),
        )
}
