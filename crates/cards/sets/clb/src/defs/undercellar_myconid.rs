use crate::helpers::*;
use crate::ids::UNDERCELLAR_MYCONID;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Undercellar Myconid: Whenever this creature enters or dies, create a 1/1 green Saproling creature token.
// {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNDERCELLAR_MYCONID,
        "Undercellar Myconid",
        "{2}{G}",
        &["Fungus"],
        1,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_dies()]),
            vec![],
            Effect::create_tokens(token("clb", token_ids::SAPROLING), 1),
        )
        .with_text(
            "Whenever this creature enters or dies, create a 1/1 green Saproling creature token.",
        ),
    )
    .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
}
