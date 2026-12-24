use crate::helpers::*;
use crate::ids::MAWLOC;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Mawloc: Ravenous (This creature enters with X +1/+1 counters on it. If X is 5 or more, draw a card when it enters.)
// Terror from the Deep — When this creature enters, it fights up to one target creature an opponent controls. If that creature would die this turn, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MAWLOC, "Mawloc", "{X}{R}{G}", &["Tyranid"], 2, 2).ravenous().with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().opponent_controls().optional()],
            Effect::seq(vec![
                Effect::Fight { a: Objects::This, b: Objects::Target(0) },
                exile_instead_of_dying(Objects::Target(0)),
            ]),
        )
        .with_text("Terror from the Deep — When this creature enters, it fights up to one target creature an opponent controls. If that creature would die this turn, exile it instead."),
    )
}
