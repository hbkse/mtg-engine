use crate::helpers::*;
use crate::ids::GENERAL_KREAT_THE_BOLTBRINGER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// General Kreat, the Boltbringer: Whenever one or more Goblins you control attack, create a 1/1 red Goblin creature token that's tapped and attacking.
// Whenever another creature you control enters, General Kreat deals 1 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GENERAL_KREAT_THE_BOLTBRINGER,
        "General Kreat, the Boltbringer",
        "{2}{R}",
        &["Goblin", "Soldier"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::attack_with(Who::You, ObjectFilter::creature().subtype("Goblin"), 1),
            vec![],
            Effect::seq(vec![
                Effect::CreateTokens {
                    player: PlayerRef::Controller,
                    token: Box::new(token("plst", token_ids::GOBLIN_1_1_RED)),
                    count: 1.into(),
                    tapped: true,
                    counters: vec![],
                    attached_to: None,
                }
                .named("created"),
                // Rule 508.4: it enters attacking.
                Effect::PutIntoCombatAttacking(Objects::named("created")),
            ]),
        )
        .with_text("Whenever one or more Goblins you control attack, create a 1/1 red Goblin creature token that's tapped and attacking."),
    )
    .with_ability(
        Ability::triggered(another_creature_enters(), vec![], damage_each_opponent(1))
            .with_text("Whenever another creature you control enters, General Kreat deals 1 damage to each opponent."),
    )
}
