use crate::ids::MUTATIONAL_ADVANTAGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Mutational Advantage: Permanents you control with counters on them gain hexproof and indestructible until end of turn. Prevent all damage that would be dealt to those permanents this turn. Proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(MUTATIONAL_ADVANTAGE, "Mutational Advantage", "{1}{G}{U}").spell(
        vec![],
        Effect::seq(vec![
            // Rule 611.2c: the permanents are fixed as this resolves, for the damage too ("those permanents").
            Effect::call(
                "them",
                Objects::Matching(ObjectFilter::permanent().you_control().with_any_counter()),
            ),
            Effect::gain_keyword(Objects::named("them"), Keyword::Hexproof),
            Effect::gain_keyword(Objects::named("them"), Keyword::Indestructible),
            DamageShield::to(DamageTo::Each(
                ObjectFilter::permanent().among(Objects::named("them")),
            ))
            .effect(),
            Effect::Proliferate,
        ]),
    )
}
