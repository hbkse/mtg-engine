use crate::helpers::*;
use crate::ids::DEATH_TYRANT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Death Tyrant: Menace
// Negative Energy Cone — Whenever an attacking creature you control or a blocking creature an opponent controls dies, create a 2/2 black Zombie creature token.
// {5}{B}: Return this card from your graveyard to the battlefield tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEATH_TYRANT,
        "Death Tyrant",
        "{4}{B}",
        &["Beholder", "Skeleton"],
        4,
        6,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        // Rule 603.10a: judged as it last existed on the battlefield.
        Ability::triggered(
            Trigger::dies(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::creature().you_control().attacking(),
                ObjectFilter::creature().opponent_controls().is_blocking(),
            ])),
            vec![],
            Effect::create_tokens(token("afc", token_ids::ZOMBIE_2_2_BLACK), 1),
        )
        .with_text("Negative Energy Cone — Whenever an attacking creature you control or a blocking creature an opponent controls dies, create a 2/2 black Zombie creature token."),
    )
    .with_ability(graveyard_ability(
        vec![mana("{5}{B}")],
        Effect::PutOntoBattlefield {
            what: Objects::This,
            owner_controls: true,
            under: None,
            attached_to: None,
            tapped: true,
            counters: vec![],
        },
        None,
        "{5}{B}: Return this card from your graveyard to the battlefield tapped.",
    ))
}
