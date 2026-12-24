use crate::helpers::*;
use crate::ids::FRETWORK_COLONY;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Fretwork Colony: This creature can't block.
// At the beginning of your upkeep, put a +1/+1 counter on this creature and you lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FRETWORK_COLONY, "Fretwork Colony", "{1}{B}", &["Insect"], 1, 1)
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBlock,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::seq(vec![
                    plus_one_counter(Objects::This),
                    lose(1, PlayerRef::Controller),
                ]),
            )
            .with_text("At the beginning of your upkeep, put a +1/+1 counter on this creature and you lose 1 life."),
        )
}
