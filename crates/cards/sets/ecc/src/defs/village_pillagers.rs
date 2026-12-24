use crate::helpers::*;
use crate::ids::VILLAGE_PILLAGERS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};

// Village Pillagers: Wither (This deals damage to creatures in the form of -1/-1 counters.)
// When this creature enters, it deals 1 damage to each creature your opponents control.
// Whenever a creature an opponent controls with a counter on it dies, you create a tapped Treasure token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VILLAGE_PILLAGERS,
        "Village Pillagers",
        "{3}{R}{R}",
        &["Goblin", "Warrior"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Wither])
    .with_ability(
        Ability::when_enters(Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(opponents_creature()),
            amount: Amount::Fixed(1),
        })
        .with_text(
            "When this creature enters, it deals 1 damage to each creature your opponents control.",
        ),
    )
    .with_ability(
        Ability::triggered(
            // Rule 603.10a: judged as it last existed.
            Trigger::dies(opponents_creature().with_any_counter()),
            vec![],
            Effect::create_tokens(token("ecc", token_ids::TREASURE), 1).tokens_tapped(),
        )
        .with_text("Whenever a creature an opponent controls with a counter on it dies, you create a tapped Treasure token."),
    )
}
