use crate::ids::PURITY;
use mtg_engine_core::ability::{Ability, Keyword, PreventionAmount, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Purity: Flying
// If noncombat damage would be dealt to you, prevent that damage. You gain life equal to the damage prevented this way.
// When Purity is put into a graveyard from anywhere, shuffle it into its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PURITY,
        "Purity",
        "{3}{W}{W}{W}",
        &["Elemental", "Incarnation"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Flying])
    // Rules 615.5 / 615.12: unpreventable damage gains no life.
    .with_ability(Ability::Static(StaticAbility::Prevent {
        combat: Some(false),
        to: None,
        to_player: Some(Who::You),
        from: None,
        amount: PreventionAmount::All,
        then: Some(Box::new(Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::PreventedThisWay,
        })),
    }))
    .with_ability(
        // Rule 113.6k: it triggers on the card in the graveyard, from
        // whatever zone it came.
        Ability::triggered_from_graveyard(
            Trigger::put_into_graveyard_from(ObjectFilter::attached_self(), FilterZone::Any),
            None,
            vec![],
            Effect::PutIntoLibrary {
                what: Objects::This,
                position: LibraryPosition::Shuffled,
            },
        )
        .with_text("When Purity is put into a graveyard from anywhere, shuffle it into its owner's library."),
    )
}
