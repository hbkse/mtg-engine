use crate::helpers::*;
use crate::ids::APPLE_OF_EDEN_ISU_RELIC;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayTerms, PlayUntil, PlayerRef, That};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Apple of Eden, Isu Relic: {T}, Pay 4 life, Sacrifice Apple of Eden: Look at target opponent's hand and exile those cards face down. You may play those cards this turn, and mana of any type can be spent to cast them. Until end of turn, whenever you play a land or cast a spell this way, its owner draws a card. At the beginning of the next end step, return the exiled cards to their owner's hand. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    // Rule 400.7h: the land or spell one of the exiled cards became.
    let became_one = |zone: ObjectFilter| zone.became(Objects::named("exiled"));
    CardDefinition::artifact(APPLE_OF_EDEN_ISU_RELIC, "Apple of Eden, Isu Relic", "{4}")
        .legendary()
        .with_ability(
            Ability::activated_sorcery(
                vec![Cost::Tap, Cost::PayLife(4), Cost::SacrificeThis],
                vec![TargetSpec::opponent()],
                Effect::seq(vec![
                    Effect::look_at_hand(ControllerFilter::TargetPlayer(0)),
                    Effect::ExileFaceDown(Objects::Matching(
                        ObjectFilter::card_in_hand().controlled_by_target(0),
                    ))
                    .named("exiled"),
                    Effect::MayPlay {
                        what: Objects::named("exiled"),
                        choose: None,
                        until: PlayUntil::EndOfTurn,
                        free: false,
                        cast_only: false,
                        terms: PlayTerms {
                            any_mana: true,
                            ..Default::default()
                        },
                    },
                    Effect::delayed(
                        DelayedAt::WheneverThisTurn(Box::new(Trigger::AnyOf(vec![
                            Trigger::casts(Who::You, became_one(ObjectFilter::spell())),
                            plays_land(Who::You, became_one(ObjectFilter::permanent())),
                        ]))),
                        Effect::DrawCards {
                            player: PlayerRef::OwnerOf(That::Triggering),
                            count: Amount::Fixed(1),
                        },
                    ),
                    // Rule 603.7c: only those still exiled go back.
                    Effect::delayed(
                        DelayedAt::NextEndStep,
                        Effect::ReturnToHand(Objects::Matching(
                            ObjectFilter::card_in_exile().among(Objects::named("exiled")),
                        )),
                    ),
                ]),
            )
            .with_text("{T}, Pay 4 life, Sacrifice Apple of Eden: Look at target opponent's hand and exile those cards face down. You may play those cards this turn, and mana of any type can be spent to cast them. Until end of turn, whenever you play a land or cast a spell this way, its owner draws a card. At the beginning of the next end step, return the exiled cards to their owner's hand. Activate only as a sorcery."),
        )
}
