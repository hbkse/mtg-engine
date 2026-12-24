use crate::helpers::*;
use crate::ids::SAGU_PUMMELER;
use mtg_engine_core::ability::Keyword::Reach;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Sagu Pummeler: Reach
// Renew — {4}{G}, Exile this card from your graveyard: Put two +1/+1 counters and a reach counter on target creature. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SAGU_PUMMELER, "Sagu Pummeler", "{3}{G}", &["Beast"], 4, 4)
        .with_keywords(&[Reach])
        .with_ability(renew(
            "{4}{G}",
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 2),
                put_counters(Objects::Target(0), named("reach"), 1),
            ]),
            "Renew — {4}{G}, Exile this card from your graveyard: Put two +1/+1 counters and a reach counter on target creature. Activate only as a sorcery.",
        ))
}
