use crate::helpers::*;
use crate::ids::MARDU_ASCENDANCY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};

// Mardu Ascendancy: Whenever a nontoken creature you control attacks, create a 1/1 red Goblin creature token that's tapped and attacking.
// Sacrifice this enchantment: Creatures you control get +0/+3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MARDU_ASCENDANCY, "Mardu Ascendancy", "{R}{W}{B}")
        .with_ability(
            Ability::triggered(
                Trigger::attacks(creatures_you_control().token(false)),
                vec![],
                Effect::seq(vec![
                    Effect::CreateTokens {
                        player: PlayerRef::Controller,
                        token: Box::new(token("ktk", token_ids::GOBLIN_1_1_RED)),
                        count: Amount::Fixed(1),
                        tapped: true,
                        counters: vec![],
                        attached_to: None,
                    }.named("created"),
                    // Rule 508.4: it enters attacking.
                    Effect::PutIntoCombatAttacking(Objects::named("created")),
                ]),
            )
            .with_text("Whenever a nontoken creature you control attacks, create a 1/1 red Goblin creature token that's tapped and attacking."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeThis],
                vec![],
                pump_team(0, 3),
            )
            .with_text("Sacrifice this enchantment: Creatures you control get +0/+3 until end of turn."),
        )
}
