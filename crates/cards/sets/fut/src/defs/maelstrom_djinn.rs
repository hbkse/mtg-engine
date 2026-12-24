use crate::helpers::*;
use crate::ids::MAELSTROM_DJINN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::ContinuousEffectKind;

// Maelstrom Djinn: Flying
// Morph {2}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
// When this creature is turned face up, put two time counters on it and it gains vanishing. (At the beginning of your upkeep, remove a time counter from it. When the last is removed, sacrifice it.)
pub fn card() -> CardDefinition {
    // Rule 611.2a: it gains vanishing with no stated duration: permanently.
    let mut effects = vec![put_counters(Objects::This, CounterKind::time(), 2)];
    effects.extend(
        Ability::vanishing(None)
            .into_iter()
            .map(|a| Effect::Continuous {
                what: Objects::This,
                kind: ContinuousEffectKind::GainAbility(Box::new(a)),
                until_end_of_turn: false,
            }),
    );
    CardDefinition::creature(
        MAELSTROM_DJINN,
        "Maelstrom Djinn",
        "{7}{U}",
        &["Djinn"],
        5,
        6,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::morph("{2}{U}"))
    .with_ability(
        Ability::triggered(Trigger::turned_face_up(), vec![], Effect::seq(effects))
            .with_text("When this creature is turned face up, put two time counters on it and it gains vanishing."),
    )
}
