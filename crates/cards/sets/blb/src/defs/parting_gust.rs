use crate::ids::PARTING_GUST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::mechanics::gift::Gift;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Parting Gust: Gift a tapped Fish (You may promise an opponent a gift as you cast this spell. If you do, they create a tapped 1/1 blue Fish creature token before its other effects.)
// Exile target nontoken creature. If the gift wasn't promised, return that card to the battlefield under its owner's control with a +1/+1 counter on it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PARTING_GUST, "Parting Gust", "{W}{W}")
        .gift(Gift::TappedFish)
        .spell(
            vec![TargetSpec::object(ObjectFilter::creature().token(false))],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)),
                Effect::when(
                    Condition::Not(Box::new(Condition::GiftPromised)),
                    // "That card": the target, as the card it became in
                    // exile (603.7c).
                    Effect::Delayed {
                        at: DelayedAt::NextEndStep,
                        effect: Box::new(Effect::PutOntoBattlefield {
                            what: Objects::Target(0),
                            owner_controls: true,
                            under: None,
                            attached_to: None,
                            tapped: false,
                            counters: vec![(CounterKind::PlusOnePlusOne, Amount::Fixed(1))],
                        }),
                        targets: vec![],
                        this_turn: false,
                    },
                ),
            ]),
        )
}
