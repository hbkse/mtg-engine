use crate::ids::DEFENESTRATE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Defenestrate: Destroy target creature without flying.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DEFENESTRATE, "Defenestrate", "{2}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().without_keyword(Keyword::Flying),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
