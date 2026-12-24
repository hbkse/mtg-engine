use crate::helpers::*;
use crate::ids::LEAFDRAKE_ROOST;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Leafdrake Roost: Enchant land
// Enchanted land has "{G}{U}, {T}: Create a 2/2 green and blue Drake creature token with flying."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        LEAFDRAKE_ROOST,
        "Leafdrake Roost",
        "{3}{G}{U}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        // The land's controller makes the token (rule 113.8).
        ability: Box::new(
            Ability::activated(
                vec![mana("{G}{U}"), Cost::Tap],
                vec![],
                Effect::create_tokens(token("cma", token_ids::DRAKE_2_2_BLUE_GREEN), 1),
            )
            .with_text(
                "{G}{U}, {T}: Create a 2/2 green and blue Drake creature token with flying.",
            ),
        ),
    }))
}
