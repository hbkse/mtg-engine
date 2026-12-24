use crate::ids::SISTER_OF_SILENCE;
use mtg_engine_core::ability::{Ability, Keyword::Flash, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetFilter, TargetSpec};

// Sister of Silence: Flash
// Psychic Abomination — When this creature enters, counter target instant spell, sorcery spell, activated ability, or triggered ability.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SISTER_OF_SILENCE,
        "Sister of Silence",
        "{4}{U}",
        &["Human", "Knight"],
        3,
        3,
    )
    .with_keywords(&[Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
                TargetFilter::Object(
                    ObjectFilter::spell().any_type(&[CardType::Instant, CardType::Sorcery]),
                ),
                TargetFilter::stack_ability(ControllerFilter::Any),
            ]))],
            Effect::counter(0),
        )
        .with_text("Psychic Abomination — When this creature enters, counter target instant spell, sorcery spell, activated ability, or triggered ability."),
    )
}
