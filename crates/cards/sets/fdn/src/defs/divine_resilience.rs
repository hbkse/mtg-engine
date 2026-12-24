use crate::ids::DIVINE_RESILIENCE;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Divine Resilience: Kicker {2}{W}. Target creature you control gains indestructible until end of turn. If kicked, instead any number of target creatures you control gain indestructible.
// Rule 601.2c: kicked, it has only the "any number of targets";
// unkicked, only the one target.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DIVINE_RESILIENCE, "Divine Resilience", "{W}")
        .with_ability(Ability::kicker("{2}{W}"))
        .spell(
            vec![
                TargetSpec::creature().you_control().unless_kicked(),
                TargetSpec::creature()
                    .you_control()
                    .any_number()
                    .if_kicked(),
            ],
            Effect::gain_keyword(Objects::EachTarget, Indestructible),
        )
}
