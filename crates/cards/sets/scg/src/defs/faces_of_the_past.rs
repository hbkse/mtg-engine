use crate::ids::FACES_OF_THE_PAST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Faces of the Past: Whenever a creature dies, tap all untapped creatures that share a creature type with it or untap all tapped creatures that share a creature type with it.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FACES_OF_THE_PAST, "Faces of the Past", "{2}{U}").with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature()),
            vec![],
            Effect::ChoiceOf(vec![
                Effect::Tap(Objects::Matching(sharing(false))),
                Effect::Untap(Objects::Matching(sharing(true))),
            ]),
        )
        .with_text("Whenever a creature dies, tap all untapped creatures that share a creature type with it or untap all tapped creatures that share a creature type with it."),
    )
}

/// The creatures, tapped or untapped, that share a creature type with the
/// creature that died.
fn sharing(tapped: bool) -> ObjectFilter {
    ObjectFilter::creature().tapped(tapped).shares(
        SharedQuality::CreatureType,
        ObjectFilter::permanent().among(Objects::Triggering),
    )
}
