use crate::helpers::*;
use crate::ids::RANK_OFFICER;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Rank Officer: When this creature enters, you may discard a card. If you do, create a 2/2 black Zombie creature token.
// {1}{B}, {T}, Exile a creature card from your graveyard: Each opponent loses 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RANK_OFFICER,
        "Rank Officer",
        "{3}{B}",
        &["Zombie", "Soldier"],
        3,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Discard { count: 1 },
                then: Some(Box::new(Effect::create_tokens(
                    token("mh1", token_ids::ZOMBIE_2_2_BLACK),
                    1,
                ))),
                otherwise: None,
            },
        )
        .with_text("When this creature enters, you may discard a card. If you do, create a 2/2 black Zombie creature token."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}{B}"),
                Cost::Tap,
                Cost::ExileMatching(creature_card_in_your_graveyard()),
            ],
            vec![],
            lose(2, PlayerRef::EachOpponent),
        )
        .with_text("{1}{B}, {T}, Exile a creature card from your graveyard: Each opponent loses 2 life."),
    )
}
