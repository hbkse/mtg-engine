use crate::helpers::*;
use crate::ids::COMMANDING_PRESENCE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Commanding Presence: Enchant creature
// Enchanted creature gets +2/+2 and has first strike and "Whenever this creature deals combat damage to a player, create a 1/1 white Human Soldier creature token."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        COMMANDING_PRESENCE,
        "Commanding Presence",
        "{3}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::FirstStrike))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::attached_self(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                vec![],
                Effect::create_tokens(token("thb", token_ids::HUMAN_SOLDIER_1_1_WHITE), 1),
            )
            .with_text("Whenever this creature deals combat damage to a player, create a 1/1 white Human Soldier creature token."),
        ),
    }))
}
