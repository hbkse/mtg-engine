use crate::ids::INFERNAL_GENESIS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Infernal Genesis: At the beginning of each player's upkeep, that player mills a card. Then they create X 1/1 black Minion creature tokens, where X is the milled card's mana value.
// Rule 701.17d: if more than one card was milled, X is the sum.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(INFERNAL_GENESIS, "Infernal Genesis", "{4}{B}{B}").with_ability(
        mtg_engine_core::ability::Ability::triggered(
            mtg_engine_core::ability::Trigger::step_begins(mtg_engine_core::turn::Step::Upkeep, mtg_engine_core::ability::Who::Any),
            vec![],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Triggering,
                    count: Amount::Fixed(1),
                }.named("milled"),
                Effect::CreateTokens {
                    player: PlayerRef::Triggering,
                    token: Box::new(CardDefinition::creature_token(
                        "Minion",
                        &[mtg_engine_core::mana::Color::Black],
                        &["Minion"],
                        1,
                        1,
                    )),
                    count: Amount::Aggregate {
                        over: mtg_engine_core::effect::Objects::named("milled"),
                        what: mtg_engine_core::effect::Aggregate::TotalManaValue,
                    },
                    tapped: false,
                    counters: vec![],
                    attached_to: None,
                },
            ]),
        )
        .with_text("At the beginning of each player's upkeep, that player mills a card. Then they create X 1/1 black Minion creature tokens, where X is the milled card's mana value."),
    )
}
