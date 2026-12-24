use crate::helpers::*;
use crate::ids::FLEET_SWALLOWER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Fleet Swallower: Whenever this creature attacks, target player mills half their library, rounded up.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLEET_SWALLOWER,
        "Fleet Swallower",
        "{5}{U}{U}",
        &["Fish"],
        6,
        6,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::player()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Half {
                    of: Box::new(count(
                        ObjectFilter::in_zone(FilterZone::Library)
                            .owned_by(ControllerFilter::TargetPlayer(0)),
                    )),
                    round_up: true,
                },
            },
        )
        .with_text(
            "Whenever this creature attacks, target player mills half their library, rounded up.",
        ),
    )
}
