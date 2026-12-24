use crate::helpers::*;
use crate::ids::GO_SHINTAI_OF_LIFES_ORIGIN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Go-Shintai of Life's Origin: {W}{U}{B}{R}{G}, {T}: Return target enchantment card from your graveyard to the battlefield.
// Whenever Go-Shintai of Life's Origin or another nontoken Shrine you control enters, create a 1/1 colorless Shrine enchantment creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GO_SHINTAI_OF_LIFES_ORIGIN,
        "Go-Shintai of Life's Origin", "{3}{G}", &["Shrine"], 3, 4)
    .legendary()
    .also_type(CardType::Enchantment)
    .with_ability(
        Ability::activated(
            vec![mana("{W}{U}{B}{R}{G}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_type(CardType::Enchantment),
            )],
            Effect::put_onto_battlefield(Objects::Target(0)),
        )
        .with_text("{W}{U}{B}{R}{G}, {T}: Return target enchantment card from your graveyard to the battlefield."),
    )
    .with_ability(
        Ability::triggered(
            // "Nontoken" qualifies only the other Shrines (ruling).
            Trigger::enters(ObjectFilter::permanent().you_control().any_of(vec![
                ObjectFilter::attached_self(),
                ObjectFilter::permanent()
                    .subtype("Shrine")
                    .token(false)
                    .other(),
            ])),
            vec![],
            Effect::create_tokens(token("nec", token_ids::SHRINE), 1),
        )
        .with_text("Whenever Go-Shintai of Life's Origin or another nontoken Shrine you control enters, create a 1/1 colorless Shrine enchantment creature token."),
    )
}
