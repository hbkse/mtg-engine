use crate::helpers::*;
use crate::ids::BASILISK_GATE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Basilisk Gate: {T}: Add {C}.
// {2}, {T}: Target creature gets +X/+X until end of turn, where X is the number of Gates you control. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    let gates = || count(ObjectFilter::permanent().subtype("Gate").you_control());
    CardDefinition::land(BASILISK_GATE, "Basilisk Gate")
        .with_subtypes(&["Gate"])
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{2}"), Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::Pump {
                    what: Objects::Target(0),
                    power: gates(),
                    toughness: gates(),
                },
            )
            .with_text("{2}, {T}: Target creature gets +X/+X until end of turn, where X is the number of Gates you control. Activate only as a sorcery."),
        )
}
