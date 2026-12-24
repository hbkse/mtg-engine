use crate::ids::FIGHTING_CHANCE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Fighting Chance: For each blocking creature, flip a coin. If you win the flip, prevent all combat damage that would be dealt by that creature this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FIGHTING_CHANCE, "Fighting Chance", "{R}").spell(
        vec![],
        Effect::ForEachObject {
            what: Objects::Matching(ObjectFilter::creature().is_blocking()),
            effect: Box::new(Effect::flip_coin(
                Some(DamageShield::dealt_by(Objects::Affected).combat().effect()),
                None,
            )),
        },
    )
}
