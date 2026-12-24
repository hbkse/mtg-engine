use crate::helpers::*;
use crate::ids::HEADLESS_RIDER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Headless Rider: Whenever this creature or another nontoken Zombie you control dies, create a 2/2 black Zombie creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HEADLESS_RIDER,
        "Headless Rider",
        "{2}{B}",
        &["Zombie"],
        3,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::permanent().any_of(vec![
                // "Nontoken" qualifies only the others.
                ObjectFilter::attached_self(),
                ObjectFilter::permanent().subtype("Zombie").you_control().token(false).other(),
            ])),
            vec![],
            Effect::create_tokens(token("vow", token_ids::ZOMBIE_2_2_BLACK), 1),
        )
        .with_text("Whenever this creature or another nontoken Zombie you control dies, create a 2/2 black Zombie creature token."),
    )
}
