use crate::ids::WEATHERED_BODYGUARDS;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Weathered Bodyguards: As long as this creature is untapped, all combat damage that would be dealt to you by unblocked creatures is dealt to this creature instead.
// Morph {3}{W} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WEATHERED_BODYGUARDS,
        "Weathered Bodyguards",
        "{5}{W}",
        &["Human", "Soldier"],
        2,
        5,
    )
    .with_ability(Ability::as_long_as(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::attached_self().tapped(false),
        },
        StaticAbility::Replace {
            event: ProposedEvent::damage_to_player(
                Who::You,
                Some(ObjectFilter::creature().unblocked()),
                Some(true),
            ),
            instead: Instead::RedirectTo(ObjectFilter::attached_self()),
        },
    ))
    .with_ability(Ability::morph("{3}{W}"))
}
