use crate::helpers::*;
use crate::ids::STICKY_FINGERS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Sticky Fingers: Enchant creature
// Enchanted creature has menace and "Whenever this creature deals combat damage to a player, create a Treasure token." (It can't be blocked except by two or more creatures. The token is an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
// When enchanted creature dies, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        STICKY_FINGERS,
        "Sticky Fingers",
        "{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Menace))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::create_tokens(token("snc", token_ids::TREASURE), 1),
            )
            .with_text(
                "Whenever this creature deals combat damage to a player, create a Treasure token.",
            ),
        ),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached()),
            vec![],
            Effect::draw(1),
        )
        .with_text("When enchanted creature dies, draw a card."),
    )
}
