use crate::ids::VIGOR;
use mtg_engine_core::ability::{Ability, Keyword, PreventionAmount, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Vigor: Trample
// If damage would be dealt to another creature you control, prevent that damage. Put a +1/+1 counter on that creature for each 1 damage prevented this way.
// When Vigor is put into a graveyard from anywhere, shuffle it into its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIGOR,
        "Vigor",
        "{3}{G}{G}{G}",
        &["Elemental", "Incarnation"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Trample])
    // Rule 615.5: the damaged creature is what the event was about; 615.12:
    // unpreventable damage puts no counters.
    .with_ability(Ability::Static(StaticAbility::Prevent {
        combat: None,
        to: Some(ObjectFilter::creature().you_control().other()),
        to_player: None,
        from: None,
        amount: PreventionAmount::All,
        then: Some(Box::new(Effect::PutCounters {
            on: Objects::Triggering,
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::PreventedThisWay,
        })),
    }))
    .with_ability(
        Ability::triggered_from_graveyard(
            Trigger::put_into_graveyard_from(ObjectFilter::attached_self(), FilterZone::Any),
            None,
            vec![],
            Effect::PutIntoLibrary {
                what: Objects::This,
                position: LibraryPosition::Shuffled,
            },
        )
        .with_text("When Vigor is put into a graveyard from anywhere, shuffle it into its owner's library."),
    )
}
