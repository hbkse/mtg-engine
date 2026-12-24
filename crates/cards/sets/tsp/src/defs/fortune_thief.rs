use crate::ids::FORTUNE_THIEF;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;

// Fortune Thief: Damage that would reduce your life total to less than 1 reduces it to 1 instead.
// Morph {R}{R} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FORTUNE_THIEF,
        "Fortune Thief",
        "{4}{R}",
        &["Human", "Rogue"],
        0,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::damage_to_player(Who::You, None, None),
        instead: Instead::ReducesLifeTotalTo(1),
    }))
    .with_ability(Ability::morph("{R}{R}"))
}
