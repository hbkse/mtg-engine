use crate::ids::EMPYRIAL_ARCHANGEL;
use mtg_engine_core::ability::{Ability, Instead, Keyword, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Empyrial Archangel: Flying
// Shroud (This creature can't be the target of spells or abilities.)
// All damage that would be dealt to you is dealt to this creature instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EMPYRIAL_ARCHANGEL,
        "Empyrial Archangel",
        "{4}{G}{W}{W}{U}",
        &["Angel"],
        5,
        8,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Shroud])
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::damage_to_player(Who::You, None, None),
        instead: Instead::RedirectTo(ObjectFilter::attached_self()),
    }))
}
