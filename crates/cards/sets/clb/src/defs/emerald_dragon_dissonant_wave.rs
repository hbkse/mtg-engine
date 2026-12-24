use crate::helpers::*;
use crate::ids::EMERALD_DRAGON_DISSONANT_WAVE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{
    ControllerFilter, FilterZone, ObjectFilter, TargetFilter, TargetSpec,
};

// Emerald Dragon: Flying, trample
// // Dissonant Wave: Counter target activated or triggered ability from a noncreature source. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EMERALD_DRAGON_DISSONANT_WAVE,
        "Emerald Dragon",
        "{4}{G}{G}",
        &["Dragon"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Trample])
    .with_adventure(
        CardDefinition::instant(EMERALD_DRAGON_DISSONANT_WAVE, "Dissonant Wave", "{2}{G}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![TargetSpec::with_filter(
                    TargetFilter::stack_ability(ControllerFilter::Any).from_source(
                        ObjectFilter::in_zone(FilterZone::Any).not_type(CardType::Creature),
                    ),
                )],
                Effect::counter(0),
            ),
    )
}
