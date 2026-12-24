use crate::ids::DOORMAN;
use mtg_engine_core::ability::{Ability, Cost, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Doorman: {T}: Until end of turn, target creature can't be blocked by creatures with power 2 or less and/or Walls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DOORMAN, "Doorman", "{1}{G}", &["Mutant", "Hero"], 2, 3)
        .legendary()
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::restrict(
                    Objects::Target(0),
                    Restriction::CantBeBlockedBy(ObjectFilter::creature().any_of(vec![
                        ObjectFilter::creature().max_power(2),
                        ObjectFilter::creature().subtype("Wall"),
                    ])),
                ),
            )
            .with_text("{T}: Until end of turn, target creature can't be blocked by creatures with power 2 or less and/or Walls."),
        )
}
