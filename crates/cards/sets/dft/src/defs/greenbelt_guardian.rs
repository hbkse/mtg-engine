use crate::helpers::*;
use crate::ids::GREENBELT_GUARDIAN;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Greenbelt Guardian: {G}: Target creature gains trample until end of turn.
// Exhaust — {3}{G}: Put three +1/+1 counters on this creature. (Activate each exhaust ability only once.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GREENBELT_GUARDIAN,
        "Greenbelt Guardian",
        "{1}{G}",
        &["Elf", "Ranger"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(cost("{G}"))],
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
        )
        .with_text("{G}: Target creature gains trample until end of turn."),
    )
    .with_ability(
        Ability::exhaust(
            vec![Cost::Mana(cost("{3}{G}"))],
            vec![],
            Effect::plus_one_counters_on_self(3),
            false,
        )
        .with_text("Exhaust — {3}{G}: Put three +1/+1 counters on this creature."),
    )
}
