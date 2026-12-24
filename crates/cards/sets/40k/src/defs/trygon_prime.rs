use crate::helpers::*;
use crate::ids::TRYGON_PRIME;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Trygon Prime: Subterranean Assault — Whenever this creature attacks, put a +1/+1 counter on it and a +1/+1 counter on up to one other target attacking creature. That creature can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TRYGON_PRIME, "Trygon Prime", "{2}{G}{U}", &["Tyranid"], 4, 4).with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(ObjectFilter::creature().attacking().other()).optional()],
            Effect::seq(vec![
                plus_one(Objects::This, 1),
                plus_counter(0),
                // "That creature" is the target.
                Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
            ]),
        )
        .with_text("Subterranean Assault — Whenever this creature attacks, put a +1/+1 counter on it and a +1/+1 counter on up to one other target attacking creature. That creature can't be blocked this turn."),
    )
}
