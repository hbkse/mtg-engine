use crate::helpers::*;
use crate::ids::ROTWIDOW_PACK;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Rotwidow Pack: Reach
// {3}{B}{G}, Exile a creature card from your graveyard: Create a 1/2 green Spider creature token with reach, then each opponent loses 1 life for each Spider you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ROTWIDOW_PACK, "Rotwidow Pack", "{2}{B}{G}", &["Spider"], 2, 4)
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::activated(
            vec![mana("{3}{B}{G}"), Cost::ExileMatching(creature_card_in_your_graveyard())],
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("mh1", token_ids::SPIDER_1_2_GREEN), 1),
                Effect::LoseLife {
                    player: PlayerRef::EachOpponent,
                    amount: count(of_type("Spider").you_control()),
                },
            ]),
        )
        .with_text("{3}{B}{G}, Exile a creature card from your graveyard: Create a 1/2 green Spider creature token with reach, then each opponent loses 1 life for each Spider you control."),
    )
}
