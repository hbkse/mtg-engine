use crate::helpers::*;
use crate::ids::JESTERS_SCEPTER;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate, SharedQuality, TargetSpec};

// Jester's Scepter: When this artifact enters, exile the top five cards of target player's library face down. You may look at those cards for as long as they remain exiled.
// {2}, {T}, Put a card exiled with this artifact into its owner's graveyard: Counter target spell if it has the same name as that card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(JESTERS_SCEPTER, "Jester's Scepter", "{3}")
        .with_ability(
            Ability::triggered(
                mtg_engine_core::ability::Trigger::this_enters(),
                vec![TargetSpec::player()],
                Effect::ExileFaceDownWithSource(Objects::TopOfLibrary {
                    of: PlayerRef::Target(0),
                    count: Box::new(Amount::Fixed(5)),
                }),
            )
            .with_text("When this artifact enters, exile the top five cards of target player's library face down."),
        )
        .with_ability(Ability::Static(StaticAbility::MayLookAt(
            ObjectFilter::card_in_exile().exiled_with_source(),
        )))
        .with_ability(
            Ability::activated(
                vec![
                    mana("{2}"),
                    Cost::Tap,
                    Cost::put_into_graveyard(ObjectFilter::card_in_exile().exiled_with_source(), 1),
                ],
                vec![TargetSpec::spell()],
                Effect::when(
                    // The paid card and the target spell share a name.
                    Condition::Matches {
                        what: Objects::PaidForCost,
                        filter: ObjectFilter::in_zone(FilterZone::Any).shares(
                            SharedQuality::Name,
                            ObjectFilter::spell().with(Predicate::IsTarget(0)),
                        ),
                    },
                    Effect::counter(0),
                ),
            )
            .with_text("{2}, {T}, Put a card exiled with this artifact into its owner's graveyard: Counter target spell if it has the same name as that card."),
        )
}
