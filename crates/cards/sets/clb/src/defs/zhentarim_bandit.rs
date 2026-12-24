use crate::helpers::*;
use crate::ids::ZHENTARIM_BANDIT;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};

// Zhentarim Bandit: Whenever this creature attacks, you may pay 1 life. If you do, create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
    ZHENTARIM_BANDIT,
    "Zhentarim Bandit",
    "{1}{B}",
    &["Halfling", "Rogue"],
    2,
    1,
)
.with_ability(
    Ability::when_attacks(Effect::PayOrElse {
        payer: PlayerRef::Controller,
        cost: ResolutionCost::Life {
            amount: Amount::Fixed(1),
        },
        then: Some(Box::new(Effect::create_tokens(
            token("clb", token_ids::TREASURE),
            1,
        ))),
        otherwise: None,
    })
    .with_text("Whenever this creature attacks, you may pay 1 life. If you do, create a Treasure token."),
)
}
