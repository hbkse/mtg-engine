use crate::helpers::*;
use crate::ids::FIGHT_AS_ONE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Fight as One: Choose one or both —
// • Target Human creature you control gets +1/+1 and gains indestructible until end of turn.
// • Target non-Human creature you control gets +1/+1 and gains indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FIGHT_AS_ONE, "Fight as One", "{W}")
        .modal_choose(
            2,
            false,
            vec![
                (
                    vec![TargetSpec::object(creatures_you_control().subtype("Human"))],
                    pump_and_grant(0, 1, 1, Keyword::Indestructible),
                ),
                (
                    vec![TargetSpec::object(
                        creatures_you_control().not_subtype("Human"),
                    )],
                    pump_and_grant(0, 1, 1, Keyword::Indestructible),
                ),
            ],
        )
        .choosing_at_least(1)
}
