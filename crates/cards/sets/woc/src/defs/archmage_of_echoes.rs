use crate::ids::ARCHMAGE_OF_ECHOES;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Archmage of Echoes: Flying, ward {2}
// Whenever you cast a Faerie or Wizard permanent spell, copy it. (The copy becomes a token.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCHMAGE_OF_ECHOES,
        "Archmage of Echoes",
        "{4}{U}",
        &["Faerie", "Wizard"],
        4,
        4,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(
        Ability::triggered(
            // Rule 110.4b: a spell of a permanent type.
            Trigger::you_cast(
                ObjectFilter::spell()
                    .any_type(&CardType::PERMANENT_TYPES)
                    .subtype("Faerie")
                    .subtype("Wizard"),
            ),
            vec![],
            Effect::copy_spell_same_targets(Objects::Triggering),
        )
        .with_text("Whenever you cast a Faerie or Wizard permanent spell, copy it."),
    )
}
