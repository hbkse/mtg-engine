use crate::ids::BROKERS_CONFLUENCE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Brokers Confluence: Choose three. You may choose the same mode more than once.
// • Proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)
// • Target creature phases out. (Treat it and anything attached to it as though they don't exist until its controller's next turn.)
// • Counter target activated or triggered ability.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BROKERS_CONFLUENCE, "Brokers Confluence", "{2}{G}{W}{U}").modal_choose(
        3,
        true,
        vec![
            (vec![], Effect::Proliferate),
            (
                vec![TargetSpec::creature()],
                Effect::phase_out(Objects::Target(0)),
            ),
            (vec![TargetSpec::stack_ability()], Effect::counter(0)),
        ],
    )
}
