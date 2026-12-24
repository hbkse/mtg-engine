use crate::helpers::*;
use crate::ids::STARKE_OF_RATH;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Starke of Rath: {T}: Destroy target artifact or creature. That permanent's controller gains control of Starke. (This effect lasts indefinitely.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STARKE_OF_RATH,
        "Starke of Rath",
        "{1}{R}{R}",
        &["Human", "Rogue"],
        2,
        2,
    )
    .legendary()
    // Rule 608.2h: the player who last controlled it.
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(artifact_or_creature())],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                Effect::GainControl {
                    what: Objects::This,
                    player: PlayerRef::ControllerOfTarget(0),
                    until_end_of_turn: false,
                },
            ]),
        )
        .with_text("{T}: Destroy target artifact or creature. That permanent's controller gains control of Starke."),
    )
}
