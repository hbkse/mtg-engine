use crate::helpers::*;
use crate::ids::VERDELOTH_THE_ANCIENT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Verdeloth the Ancient: Kicker {X} (You may pay an additional {X} as you cast this spell.)
// Saproling creatures and other Treefolk creatures get +1/+1.
// When Verdeloth enters, if it was kicked, create X 1/1 green Saproling creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VERDELOTH_THE_ANCIENT,
        "Verdeloth the Ancient",
        "{4}{G}{G}",
        &["Treefolk"],
        4,
        7,
    )
    .legendary()
    .with_ability(Ability::kicker("{X}"))
    .with_ability(Ability::anthem(
        ObjectFilter::creature().any_of(vec![
            ObjectFilter::creature().subtype("Saproling"),
            ObjectFilter::creature().subtype("Treefolk").other(),
        ]),
        1,
        1,
    ))
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Kicked,
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("tsb", token_ids::SAPROLING),
                Amount::X,
            ),
        )
        .with_text("When Verdeloth enters, if it was kicked, create X 1/1 green Saproling creature tokens."),
    )
}
