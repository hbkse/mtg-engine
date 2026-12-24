use crate::helpers::*;
use crate::ids::APOTHECARY_WHITE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Apothecary White: Vigilance
// Whenever you attack, you create a Food token for each player being attacked. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// {W}, {T}, Tap X untapped Foods you control: Create X 1/1 white Human creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(APOTHECARY_WHITE, "Apothecary White", "{3}{W}", &["Human", "Cleric"], 3, 4)
        .legendary()
        .with_keywords(&[Keyword::Vigilance])
        .with_ability(
            Ability::triggered(
                Trigger::attack(Who::You, 1),
                vec![],
                Effect::CreateTokens {
                    player: PlayerRef::Controller,
                    token: Box::new(token("clu", token_ids::FOOD)),
                    count: Amount::CountPlayers {
                        players: PlayerRef::EachPlayer,
                        condition: Box::new(Condition::AmountAtLeast {
                            amount: count(
                                ObjectFilter::creature()
                                    .attacking_player(ControllerFilter::ThatPlayer),
                            ),
                            n: 1,
                        }),
                    },
                    tapped: false,
                    counters: vec![],
                    attached_to: None,
                },
            )
            .with_text("Whenever you attack, you create a Food token for each player being attacked. (It's an artifact with \"{2}, {T}, Sacrifice this token: You gain 3 life.\")"),
        )
        .with_ability(
            Ability::activated(
                vec![
                    mana("{W}"),
                    Cost::Tap,
                    Cost::TapXMatching(ObjectFilter::permanent().subtype("Food").you_control()),
                ],
                vec![],
                Effect::CreateTokens {
                    player: PlayerRef::Controller,
                    token: Box::new(token("clu", token_ids::HUMAN_1_1_WHITE)),
                    count: Amount::X,
                    tapped: false,
                    counters: vec![],
                    attached_to: None,
                },
            )
            .with_text("{W}, {T}, Tap X untapped Foods you control: Create X 1/1 white Human creature tokens."),
        )
}
