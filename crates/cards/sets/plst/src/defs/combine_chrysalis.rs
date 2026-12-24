use crate::helpers::{creatures_you_control, mana, token};
use crate::ids::COMBINE_CHRYSALIS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Combine Chrysalis: Creature tokens you control have flying.
// {2}{G}{U}, {T}, Sacrifice a token: Create a 4/4 green Beast creature token. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(COMBINE_CHRYSALIS, "Combine Chrysalis", "{G}{U}")
        .with_ability(Ability::grant(creatures_you_control().token(true), Keyword::Flying))
        .with_ability(
            Ability::activated_sorcery(
                vec![
                    mana("{2}{G}{U}"),
                    Cost::Tap,
                    // Any token, not only a creature.
                    Cost::SacrificeMatching(ObjectFilter::permanent().token(true).you_control()),
                ],
                vec![],
                Effect::create_tokens(token("mh2", token_ids::BEAST_4_4_GREEN), 1),
            )
            .with_text("{2}{G}{U}, {T}, Sacrifice a token: Create a 4/4 green Beast creature token. Activate only as a sorcery."),
        )
}
