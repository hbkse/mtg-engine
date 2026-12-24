use crate::ids::XATHRID_NECROMANCER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Xathrid Necromancer: Whenever this creature or another Human creature you control dies, create a tapped 2/2 black Zombie creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        XATHRID_NECROMANCER,
        "Xathrid Necromancer",
        "{2}{B}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(
        // Rule 603.10a: judged as they last existed on the battlefield.
        Ability::triggered(
            Trigger::dies(ObjectFilter::permanent().you_control().any_of(vec![
                ObjectFilter::attached_self(),
                ObjectFilter::creature().subtype("Human"),
            ])),
            vec![],
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(crate::helpers::token("m14", token_ids::ZOMBIE_2_2_BLACK)),
                count: Amount::Fixed(1),
                tapped: true,
                counters: vec![],
                attached_to: None,
            },
        )
        .with_text("Whenever this creature or another Human creature you control dies, create a tapped 2/2 black Zombie creature token."),
    )
}
