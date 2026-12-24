use crate::helpers::*;
use crate::ids::COPPER_LEAF_ANGEL;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Copper-Leaf Angel: Flying
// {T}, Sacrifice X lands: Put X +1/+1 counters on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COPPER_LEAF_ANGEL,
        "Copper-Leaf Angel",
        "{5}",
        &["Angel"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::SacrificeX(ObjectFilter::permanent().with_type(CardType::Land)),
            ],
            vec![],
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::X,
            },
        )
        .with_text("{T}, Sacrifice X lands: Put X +1/+1 counters on this creature."),
    )
}
