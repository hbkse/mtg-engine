use crate::helpers::*;
use crate::ids::BRIMAZ_KING_OF_ORESKOS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Brimaz, King of Oreskos: Vigilance. Whenever Brimaz attacks, create a 1/1 white Cat Soldier creature token with vigilance that's attacking. Whenever Brimaz blocks a creature, create a 1/1 white Cat Soldier creature token with vigilance that's blocking that creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRIMAZ_KING_OF_ORESKOS,
        "Brimaz, King of Oreskos",
        "{1}{W}{W}",
        &["Cat", "Soldier"],
        3,
        4,
    )
    .legendary()
    .with_keywords(&[Vigilance])
    .with_ability(
        Ability::when_attacks(Effect::seq(vec![
            Effect::create_tokens(token("bng", token_ids::CAT_SOLDIER), 1).named("created"),
            // Rule 508.4.
            Effect::PutIntoCombatAttacking(Objects::named("created")),
        ]))
        .with_text("Whenever Brimaz attacks, create a 1/1 white Cat Soldier creature token with vigilance that's attacking."),
    )
    .with_ability(
        Ability::triggered(
            // Rule 509.3b: once for each creature it blocks.
            Trigger::Blocks {
                what: ObjectFilter::attached_self(),
                each_creature: true,
                blocked: None,
            },
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("bng", token_ids::CAT_SOLDIER), 1).named("created"),
                // Rule 509.4.
                Effect::PutIntoCombatBlocking {
                    what: Objects::named("created"),
                    attacker: Objects::Triggering,
                },
            ]),
        )
        .with_text("Whenever Brimaz blocks a creature, create a 1/1 white Cat Soldier creature token with vigilance that's blocking that creature."),
    )
}
