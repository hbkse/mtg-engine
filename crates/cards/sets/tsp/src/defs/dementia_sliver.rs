use crate::ids::DEMENTIA_SLIVER;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, EnterChoiceKind, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter, TargetSpec};

// Dementia Sliver: All Slivers have "{T}: Choose a card name. Target opponent reveals a card at random from their hand. If that card has the chosen name, that player discards it. Activate only during your turn."
pub fn card() -> CardDefinition {
    let their_hand = || ObjectFilter::card_in_hand().owned_by(ControllerFilter::TargetPlayer(0));
    CardDefinition::creature(
        DEMENTIA_SLIVER,
        "Dementia Sliver",
        "{3}{U}{B}",
        &["Sliver"],
        3,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::permanent().subtype("Sliver"),
        ability: Box::new(
            Ability::Activated(ActivatedAbility {
                condition: Some(Condition::YourTurn),
                ..ActivatedAbility::new(
                    vec![Cost::Tap],
                    vec![TargetSpec::opponent()],
                    Effect::seq(vec![
                        Effect::ChooseCardName(EnterChoiceKind::CardName),
                        Effect::ChooseAtRandom {
                            among: Objects::Matching(their_hand()),
                            filter: their_hand(),
                            count: 1,
                        }.named("chosen"),
                        Effect::Reveal(Objects::named("chosen")).named("revealed"),
                        Effect::when(
                            Condition::Matches {
                                what: Objects::named("revealed"),
                                filter: ObjectFilter::in_zone(FilterZone::Any).chosen_name(),
                            },
                            Effect::DiscardObjects(Objects::named("revealed")),
                        ),
                    ]),
                )
            })
            .with_text("{T}: Choose a card name. Target opponent reveals a card at random from their hand. If that card has the chosen name, that player discards it. Activate only during your turn."),
        ),
    }))
}
