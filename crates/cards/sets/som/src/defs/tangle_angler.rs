use crate::helpers::*;
use crate::ids::TANGLE_ANGLER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::*;

// Tangle Angler: Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in the form of poison counters.)
// {G}: Target creature blocks this creature this turn if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TANGLE_ANGLER,
        "Tangle Angler",
        "{3}{G}",
        &["Phyrexian", "Horror"],
        1,
        5,
    )
    .with_keywords(&[Keyword::Infect])
    .with_ability(
        Ability::activated(
            vec![mana("{G}")],
            vec![TargetSpec::creature()],
            Effect::must_block(Objects::Target(0), Objects::This),
        )
        .with_text("{G}: Target creature blocks this creature this turn if able."),
    )
}
