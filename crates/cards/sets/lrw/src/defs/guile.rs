use crate::ids::GUILE;
use mtg_engine_core::ability::{
    Ability, Instead, ProposedEvent, Restriction, StaticAbility, Trigger, Who,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Guile: This creature can't be blocked except by three or more creatures.
// If a spell or ability you control would counter a spell, instead exile that spell and you may play that card without paying its mana cost.
// When Guile is put into a graveyard from anywhere, shuffle it into its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GUILE,
        "Guile",
        "{3}{U}{U}{U}",
        &["Elemental", "Incarnation"],
        6,
        6,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::MinBlockers(3),
    }))
    // Rule 614.1a: the spell is exiled, never countered (ruling); the
    // countering spell or ability then goes on resolving.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::SpellCountered {
            by: Who::You,
            what: ObjectFilter::spell(),
            by_spell: None,
        },
        instead: Instead::Effect(Box::new(Effect::seq(vec![
            Effect::exile(Objects::Triggering).named("exiled"),
            Effect::may_cast(Objects::named("exiled"), true),
        ]))),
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
        .with_text("When Guile is put into a graveyard from anywhere, shuffle it into its owner's library."),
    )
}
