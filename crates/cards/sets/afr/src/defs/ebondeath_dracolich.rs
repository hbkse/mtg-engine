use crate::ids::EBONDEATH_DRACOLICH;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Ebondeath, Dracolich: Flash
// Flying
// Ebondeath enters tapped.
// You may cast this card from your graveyard if a creature not named Ebondeath, Dracolich died this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EBONDEATH_DRACOLICH,
        "Ebondeath, Dracolich",
        "{2}{B}{B}",
        &["Zombie", "Dragon"],
        5,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Flash, Keyword::Flying])
    .with_ability(Ability::enters_tapped())
    .with_ability(Ability::CastFromGraveyardIf(Condition::happened_this_turn(
        EventFilter::dies(
            ObjectFilter::creature().except(ObjectFilter::creature().named("Ebondeath, Dracolich")),
        ),
    )))
}
