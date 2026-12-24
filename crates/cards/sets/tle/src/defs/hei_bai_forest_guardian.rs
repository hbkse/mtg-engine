use crate::helpers::*;
use crate::ids::HEI_BAI_FOREST_GUARDIAN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{
    Amount, CardDestination, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Hei Bai, Forest Guardian: When Hei Bai enters, reveal cards from the top of your library until you reveal a Shrine card. You may put that card onto the battlefield. Then shuffle.
// {W}{U}{B}{R}{G}, {T}: For each legendary enchantment you control, create a 1/1 colorless Spirit creature token with "This token can't block or be blocked by non-Spirit creatures."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HEI_BAI_FOREST_GUARDIAN,
        "Hei Bai, Forest Guardian",
        "{3}{G}",
        &["Bear", "Spirit"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::seq(vec![
                Effect::RevealUntil {
                    player: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_library().subtype("Shrine"),
                    destination: CardDestination::Stay,
                    rest: RestDestination::Stay,
                    count: None,
                    choose: None,
                }
                .named("shrine"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("shrine"),
                        n: 1,
                    },
                    Effect::Optional {
                        effect: Box::new(Effect::put_onto_battlefield(Objects::named("shrine"))),
                    },
                ),
                Effect::Shuffle {
                    player: PlayerRef::Controller,
                },
            ]),
        )
        .with_text("When Hei Bai enters, reveal cards from the top of your library until you reveal a Shrine card. You may put that card onto the battlefield. Then shuffle."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}{U}{B}{R}{G}"), Cost::Tap],
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("tla", token_ids::SPIRIT_1_1_COLORLESS_THIS_TOKEN_CANT_BLOCK),
                count(
                    ObjectFilter::permanent()
                        .with_type(CardType::Enchantment)
                        .supertype(Supertype::Legendary)
                        .you_control(),
                ),
            ),
        )
        .with_text("{W}{U}{B}{R}{G}, {T}: For each legendary enchantment you control, create a 1/1 colorless Spirit creature token with \"This token can't block or be blocked by non-Spirit creatures.\""),
    )
}
