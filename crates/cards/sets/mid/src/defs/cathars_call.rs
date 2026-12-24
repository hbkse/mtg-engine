use crate::helpers::*;
use crate::ids::CATHARS_CALL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Cathar's Call: Enchant creature
// Enchanted creature has vigilance and "At the beginning of your end step, create a 1/1 white Human creature token."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CATHARS_CALL,
        "Cathar's Call",
        "{2}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::grant(ObjectFilter::attached(), Vigilance))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                Effect::create_tokens(token("mid", token_ids::HUMAN_1_1_WHITE), 1),
            )
            .with_text(
                "At the beginning of your end step, create a 1/1 white Human creature token.",
            ),
        ),
    }))
}
