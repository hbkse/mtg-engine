use crate::helpers::*;
use crate::ids::LOAMCRAFTER_FAUN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Loamcrafter Faun: When this creature enters, you may discard one or more land cards. When you do, return up to that many target nonland permanent cards from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOAMCRAFTER_FAUN,
        "Loamcrafter Faun",
        "{2}{G}",
        &["Satyr", "Druid"],
        3,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            // Rule 701.9a: cards chosen from the hand to the graveyard are
            // discarded. Choosing none is the choice not to.
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Controller),
                filter: ObjectFilter::card_in_hand()
                    .you_own()
                    .with_type(CardType::Land),
                min: 0,
                max: u32::MAX,
                destination: CardDestination::Graveyard,
                rest: RestDestination::Stay,
                together: vec![],
            }
            .named("discarded"),
            // Rule 603.12: "when you do" (at least one discarded).
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::named("discarded"),
                    n: 1,
                },
                Effect::ReflexiveTrigger {
                    targets: vec![
                        TargetSpec::object(nonland_permanent_card_in_your_graveyard())
                            .up_to(Amount::named("discarded")),
                    ],
                    effect: Box::new(Effect::ReturnToHand(Objects::EachTarget)),
                },
            ),
        ]))
        .with_text("When this creature enters, you may discard one or more land cards. When you do, return up to that many target nonland permanent cards from your graveyard to your hand."),
    )
}
