use crate::helpers::*;
use crate::ids::NEBUCHADNEZZAR;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, EnterChoiceKind};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Nebuchadnezzar: {X}, {T}: Choose a card name. Target opponent reveals X cards at random from their hand. Then that player discards all cards with that name revealed this way. Activate only during your turn.
pub fn card() -> CardDefinition {
    let hand = || ObjectFilter::card_in_hand().owned_by(ControllerFilter::TargetPlayer(0));
    CardDefinition::creature(
        NEBUCHADNEZZAR,
        "Nebuchadnezzar",
        "{3}{U}{B}",
        &["Human", "Wizard"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::YourTurn),
            ..ActivatedAbility::new(
                vec![mana("{X}"), Cost::Tap],
                vec![TargetSpec::opponent()],
                Effect::seq(vec![
                    Effect::ChooseCardName(EnterChoiceKind::CardName),
                    Effect::Repeat {
                        times: Amount::X,
                        effect: Box::new(
                            Effect::ChooseAtRandom {
                                among: Objects::Matching(hand()),
                                filter: hand().other_than(Objects::named("picked")),
                                count: 1,
                            }
                            .joining("picked"),
                        ),
                    },
                    Effect::Reveal(Objects::named("picked")),
                    Effect::DiscardObjects(Objects::Matching(
                        hand().among(Objects::named("picked")).chosen_name(),
                    )),
                ]),
            )
        })
        .with_text("{X}, {T}: Choose a card name. Target opponent reveals X cards at random from their hand. Then that player discards all cards with that name revealed this way. Activate only during your turn."),
    )
}
