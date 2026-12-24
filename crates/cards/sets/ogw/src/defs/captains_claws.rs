use crate::helpers::*;
use crate::ids::CAPTAINS_CLAWS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Captain's Claws: Equipped creature gets +1/+0.
// Whenever equipped creature attacks, create a 1/1 white Kor Ally creature token that's tapped and attacking.
// Equip {1}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(CAPTAINS_CLAWS, "Captain's Claws", "{2}", "{1}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
        .with_ability(
            Ability::triggered(
                Trigger::attacks(ObjectFilter::attached()),
                vec![],
                Effect::seq(vec![
                    Effect::CreateTokens {
                        player: PlayerRef::Controller,
                        token: Box::new(token("ogw", token_ids::KOR_ALLY)),
                        count: Amount::Fixed(1),
                        tapped: true,
                        counters: vec![],
                        attached_to: None,
                    }.named("created"),
                    Effect::PutIntoCombatAttacking(Objects::named("created")),
                ]),
            )
            .with_text("Whenever equipped creature attacks, create a 1/1 white Kor Ally creature token that's tapped and attacking."),
        )
}
