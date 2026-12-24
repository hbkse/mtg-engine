use crate::helpers::*;
use crate::ids::TOWER_OF_THE_MAGISTRATE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType::Colorless;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Tower of the Magistrate: {T}: Add {C}.
// {1}, {T}: Target creature gains protection from artifacts until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::land(TOWER_OF_THE_MAGISTRATE, "Tower of the Magistrate")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::gain_ability(
                    Objects::Target(0),
                    Ability::ProtectionFrom(
                        ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact),
                    ),
                ),
            )
            .with_text(
                "{1}, {T}: Target creature gains protection from artifacts until end of turn.",
            ),
        )
}
