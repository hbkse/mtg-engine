use crate::ids::PISTUS_STRIKE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Pistus Strike: Destroy target creature with flying. Its controller gets a poison counter.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PISTUS_STRIKE, "Pistus Strike", "{2}{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().with_keyword(Keyword::Flying),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            // Rule 608.2h: its controller as it last existed.
            Effect::poison_counters(PlayerRef::ControllerOfTarget(0), 1),
        ]),
    )
}
