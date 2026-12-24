use crate::helpers::*;
use crate::ids::FUNGAL_PLOTS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Fungal Plots: {1}{G}, Exile a creature card from your graveyard: Create a 1/1 green Saproling creature token.
// Sacrifice two Saprolings: You gain 2 life and draw a card.
pub fn card() -> CardDefinition {
    let saproling =
        || Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Saproling").you_control());
    CardDefinition::enchantment(FUNGAL_PLOTS, "Fungal Plots", "{1}{G}")
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}{G}"),
                    Cost::ExileMatching(creature_card_in_your_graveyard()),
                ],
                vec![],
                Effect::create_tokens(token("dom", token_ids::SAPROLING), 1),
            )
            .with_text("{1}{G}, Exile a creature card from your graveyard: Create a 1/1 green Saproling creature token."),
        )
        .with_ability(
            Ability::activated(
                vec![saproling(), saproling()],
                vec![],
                Effect::seq(vec![Effect::gain_life(2), Effect::draw(1)]),
            )
            .with_text("Sacrifice two Saprolings: You gain 2 life and draw a card."),
        )
}
