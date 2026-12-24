use crate::helpers::*;
use crate::ids::GRAF_HARVEST;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Graf Harvest: Zombies you control have menace. (They can't be blocked except by two or more creatures.)
// {3}{B}, Exile a creature card from your graveyard: Create a 2/2 black Zombie creature token.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GRAF_HARVEST, "Graf Harvest", "{B}")
        .with_ability(Ability::grant(
            ObjectFilter::permanent().subtype("Zombie").you_control(),
            Keyword::Menace,
        ))
        .with_ability(
            Ability::activated(
                vec![
                    mana("{3}{B}"),
                    Cost::exile_cards(creature_card_in_your_graveyard(), 1),
                ],
                vec![],
                Effect::create_tokens(token("emn", token_ids::ZOMBIE_2_2_BLACK), 1),
            )
            .with_text("{3}{B}, Exile a creature card from your graveyard: Create a 2/2 black Zombie creature token."),
        )
}
