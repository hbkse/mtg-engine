use crate::ids::AERIAL_PREDATION;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Aerial Predation: Destroy target creature with flying. You gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(AERIAL_PREDATION, "Aerial Predation", "{2}{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().with_keyword(Keyword::Flying),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::gain_life(2),
        ]),
    )
}
