use crate::helpers::*;
use crate::ids::HEROIC_SACRIFICE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::TargetSpec;

// Heroic Sacrifice: Choose target creature you control. Until end of turn, all damage that would be dealt to you and creatures you control is dealt to the chosen creature instead (if it's still on the battlefield). When that creature dies this turn, put its counters on up to one target creature you control and draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HEROIC_SACRIFICE, "Heroic Sacrifice", "{1}{W}").spell(
        vec![TargetSpec::creature().you_control()],
        Effect::seq(vec![
            // Rules 614.9 / 611.2c: you and the creatures you control as the
            // damage would be dealt, later arrivals included.
            DamageShield::to(DamageTo::Several(vec![
                DamageTo::Players(PlayerRef::Controller),
                DamageTo::Each(creatures_you_control()),
            ]))
            .redirect_to(DamageTo::Target(0))
            .effect(),
            // Rules 603.7b / 603.3d: its own target, chosen as it triggers.
            Effect::delayed_targeting(
                DelayedAt::LeavesBattlefield {
                    target: Objects::Target(0),
                    to_graveyard: true,
                    to_exile: false,
                    elsewhere: false,
                },
                vec![TargetSpec::creature().you_control().optional()],
                Effect::seq(vec![
                    Effect::PutItsCounters {
                        from: Objects::Triggering,
                        on: Objects::Target(0),
                    },
                    Effect::draw(1),
                ]),
            )
            .this_turn(),
        ]),
    )
}
