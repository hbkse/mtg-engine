use crate::ids::SWIFT_MANEUVER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageShield, DamageTo, Effect};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::TargetSpec;

// Swift Maneuver: Prevent the next 2 damage that would be dealt to any target this turn. Draw a card at the beginning of the next turn's upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SWIFT_MANEUVER, "Swift Maneuver", "{1}{W}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![
            DamageShield::to(DamageTo::Target(0))
                .next(Amount::Fixed(2))
                .effect(),
            Effect::delayed(DelayedAt::NextUpkeep, Effect::draw(1)),
        ]),
    )
}
