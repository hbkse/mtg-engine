use crate::helpers::*;
use crate::ids::DATA_NEW_LIFE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Objects;

// Data, New Life: Whenever you draw a card, put a +1/+1 counter on Data.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DATA_NEW_LIFE,
        "Data, New Life",
        "{1}{U}",
        &["Android", "Scientist"],
        0,
        1,
    )
    .legendary()
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, None),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Whenever you draw a card, put a +1/+1 counter on Data."),
    )
}
