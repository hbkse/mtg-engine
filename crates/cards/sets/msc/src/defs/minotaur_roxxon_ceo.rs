use crate::helpers::*;
use crate::ids::MINOTAUR_ROXXON_CEO;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Minotaur, Roxxon CEO: Whenever Minotaur, Roxxon CEO or another nontoken creature dies, you create a 2/1 black Villain creature token with menace. (It can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MINOTAUR_ROXXON_CEO,
        "Minotaur, Roxxon CEO",
        "{4}{B}{B}",
        &["Minotaur", "Villain"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            // Rule 700.4: Minotaur himself dies whatever types he has by then.
            Trigger::dies(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::attached_self(),
                ObjectFilter::creature().other().token(false),
            ])),
            vec![],
            Effect::create_tokens(token("msc", token_ids::VILLAIN), 1),
        )
        .with_text("Whenever Minotaur, Roxxon CEO or another nontoken creature dies, you create a 2/1 black Villain creature token with menace."),
    )
}
