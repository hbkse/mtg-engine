use crate::helpers::*;
use crate::ids::AVENGERS_UNDER_SIEGE;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Avengers: Under Siege: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Create two 2/1 black Villain creature tokens with menace.
// II — This Saga deals 2 damage to each non-Villain creature and each opponent.
// III — Create a Treasure token for each Villain you control.
pub fn card() -> CardDefinition {
    CardDefinition::saga(AVENGERS_UNDER_SIEGE, "Avengers: Under Siege", "{2}{B}{R}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                Effect::create_tokens(token("msh", token_ids::VILLAIN), 2),
            )
            .with_text("I — Create two 2/1 black Villain creature tokens with menace."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                // Rule 120.4d: one instruction, all at once.
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Several(vec![
                        DamageTo::Each(ObjectFilter::creature().not_subtype("Villain")),
                        DamageTo::Players(PlayerRef::EachOpponent),
                    ]),
                    amount: Amount::Fixed(2),
                },
            )
            .with_text(
                "II — This Saga deals 2 damage to each non-Villain creature and each opponent.",
            ),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::CreateTokens {
                    player: PlayerRef::Controller,
                    token: Box::new(token("msh", token_ids::TREASURE)),
                    count: count(ObjectFilter::permanent().subtype("Villain").you_control()),
                    tapped: false,
                    counters: vec![],
                    attached_to: None,
                },
            )
            .with_text("III — Create a Treasure token for each Villain you control."),
        )
}
