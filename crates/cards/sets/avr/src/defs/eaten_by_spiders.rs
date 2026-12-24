use crate::ids::EATEN_BY_SPIDERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Eaten by Spiders: Destroy target creature with flying and all Equipment attached to that creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(EATEN_BY_SPIDERS, "Eaten by Spiders", "{2}{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().with_keyword(Keyword::Flying),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Matching(
                ObjectFilter::permanent().subtype("Equipment").attached_to(
                    ObjectFilter::in_zone(FilterZone::Any).with(Predicate::IsTarget(0)),
                ),
            )),
            Effect::Destroy(Objects::Target(0)),
        ]),
    )
}
