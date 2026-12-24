use crate::helpers::*;
use crate::ids::COMMANDERS_AUTHORITY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Commander's Authority: Enchant creature
// Enchanted creature has "At the beginning of your upkeep, create a 1/1 white Human creature token."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        COMMANDERS_AUTHORITY,
        "Commander's Authority",
        "{4}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::create_tokens(token("avr", token_ids::HUMAN_1_1_WHITE), 1),
            )
            .with_text("At the beginning of your upkeep, create a 1/1 white Human creature token."),
        ),
    }))
}
