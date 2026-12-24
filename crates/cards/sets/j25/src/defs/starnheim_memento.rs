use crate::helpers::*;
use crate::ids::STARNHEIM_MEMENTO;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::TargetSpec;

// Starnheim Memento: {T}: Add {W}.
// {1}{W}, {T}: Target creature gets +1/+1 and gains flying until end of turn. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(STARNHEIM_MEMENTO, "Starnheim Memento", "{3}")
        .with_ability(Ability::tap_for_mana(ManaType::White))
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{1}{W}"), Cost::Tap],
                vec![TargetSpec::creature()],
                pump_and_grant(Objects::Target(0), 1, 1, Keyword::Flying),
            )
            .with_text("{1}{W}, {T}: Target creature gets +1/+1 and gains flying until end of turn. Activate only as a sorcery."),
        )
}
