use crate::helpers::*;
use crate::ids::MOSS_PIT_SKELETON;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, LibraryPosition, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Moss-Pit Skeleton: Kicker {3}
// If this creature was kicked, it enters with three +1/+1 counters on it.
// Whenever one or more +1/+1 counters are put on a creature you control, if this card is in your graveyard, you may put this card on top of your library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOSS_PIT_SKELETON,
        "Moss-Pit Skeleton",
        "{B}{G}",
        &["Plant", "Skeleton"],
        2,
        2,
    )
    .with_ability(Ability::kicker("{3}"))
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(3),
        condition: Some(Condition::Kicked),
    }))
    .with_ability(
        Ability::triggered_from_graveyard(
            Trigger::counters_put(creatures_you_control(), CounterKind::PlusOnePlusOne, Who::Any),
            // Rule 603.4: checked again as it resolves.
            Some(Condition::this_card_in_your_graveyard()),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::PutIntoLibrary {
                    what: Objects::This,
                    position: LibraryPosition::Top,
                }),
            },
        )
        .with_text("Whenever one or more +1/+1 counters are put on a creature you control, if this card is in your graveyard, you may put this card on top of your library."),
    )
}
