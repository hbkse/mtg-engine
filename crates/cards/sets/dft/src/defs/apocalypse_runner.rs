use crate::ids::APOCALYPSE_RUNNER;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Apocalypse Runner: {T}: Target creature you control with power 2 or less gains lifelink until end of turn and can't be blocked this turn.
// Crew 3 (Tap any number of creatures you control with total power 3 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(APOCALYPSE_RUNNER, "Apocalypse Runner", "{2}{B}{R}")
        .with_subtypes(&["Vehicle"])
        .with_pt(6, 5)
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::creature().you_control().max_power(2),
                )],
                Effect::seq(vec![
                    Effect::gain_keyword(Objects::Target(0), Keyword::Lifelink),
                    Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
                ]),
            )
            .with_text("{T}: Target creature you control with power 2 or less gains lifelink until end of turn and can't be blocked this turn."),
        )
        .with_ability(Ability::crew(3))
}
