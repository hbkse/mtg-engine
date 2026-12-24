use crate::ids::BATTLEGRACE_ANGEL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Battlegrace Angel: Flying
// Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of turn.)
// Whenever a creature you control attacks alone, it gains lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BATTLEGRACE_ANGEL,
        "Battlegrace Angel",
        "{3}{W}{W}",
        &["Angel"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::exalted())
    .with_ability(
        // Rule 506.5.
        Ability::triggered(
            Trigger::attacks_alone(ObjectFilter::creature().you_control()),
            vec![],
            Effect::gain_keyword(Objects::Triggering, Keyword::Lifelink),
        )
        .with_text(
            "Whenever a creature you control attacks alone, it gains lifelink until end of turn.",
        ),
    )
}
