use crate::helpers::*;
use crate::ids::PURSUED_WHALE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Pursued Whale: When this creature enters, each opponent creates a 1/1 red Pirate creature token with "This token can't block" and "Creatures you control attack each combat if able."
// Spells your opponents cast that target this creature cost {3} more to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PURSUED_WHALE,
        "Pursued Whale",
        "{5}{U}{U}",
        &["Whale"],
        8,
        8,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::CreateTokens {
                player: PlayerRef::EachOpponent,
                token: Box::new(token("m21", token_ids::PIRATE_1_1_RED)),
                count: Amount::Fixed(1),
                tapped: false,
                counters: vec![],
                attached_to: None,
            },
        )
        .with_text("When this creature enters, each opponent creates a 1/1 red Pirate creature token with \"This token can't block\" and \"Creatures you control attack each combat if able.\""),
    )
    // Rule 601.2f, judged with the chosen targets.
    .with_ability(Ability::Static(StaticAbility::TargetingThisCostsMore {
        casters: Who::Opponent,
        amount: 3,
    }))
}
