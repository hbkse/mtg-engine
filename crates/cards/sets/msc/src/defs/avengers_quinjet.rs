use crate::ids::AVENGERS_QUINJET;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Avengers Quinjet: Flying
// Whenever this Vehicle enters or attacks, choose one —
// • You may put a Hero creature card from your hand onto the battlefield.
// • Return target Hero creature card from your graveyard to your hand.
// Crew 3
pub fn card() -> CardDefinition {
    CardDefinition::artifact(AVENGERS_QUINJET, "Avengers Quinjet", "{5}")
        .with_subtypes(&["Vehicle"])
        .with_pt(4, 4)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::triggered_modal(
                Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
                None,
                vec![
                    (
                        vec![],
                        Effect::ChooseCards {
                            chooser: PlayerRef::Controller,
                            from: CardSource::HandOf(PlayerRef::Controller),
                            filter: ObjectFilter::card_in_hand()
                                .with_type(CardType::Creature)
                                .subtype("Hero"),
                            min: 0,
                            max: 1,
                            destination: CardDestination::Battlefield,
                            rest: RestDestination::Stay,
                            together: vec![],
                        },
                    ),
                    (
                        vec![TargetSpec::object(
                            ObjectFilter::card_in_graveyard()
                                .with_type(CardType::Creature)
                                .subtype("Hero")
                                .you_own(),
                        )],
                        Effect::ReturnToHand(Objects::Target(0)),
                    ),
                ],
                false,
            )
            .with_text("Whenever this Vehicle enters or attacks, choose one —\n• You may put a Hero creature card from your hand onto the battlefield.\n• Return target Hero creature card from your graveyard to your hand."),
        )
        .with_ability(Ability::crew(3))
}
