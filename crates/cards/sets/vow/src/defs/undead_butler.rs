use crate::helpers::*;
use crate::ids::UNDEAD_BUTLER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Undead Butler: When this creature enters, mill three cards.
// When this creature dies, you may exile it. When you do, return target creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNDEAD_BUTLER,
        "Undead Butler",
        "{1}{B}",
        &["Zombie"],
        1,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::Mill {
            player: PlayerRef::Controller,
            count: Amount::Fixed(3),
        })
        .with_text("When this creature enters, mill three cards."),
    )
    .with_ability(
        Ability::when_dies(Effect::Optional {
            effect: Box::new(Effect::seq(vec![
                Effect::exile(Objects::This),
                Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::object(creature_card_in_your_graveyard())],
                    effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
                },
            ])),
        })
        .with_text("When this creature dies, you may exile it. When you do, return target creature card from your graveyard to your hand."),
    )
}
