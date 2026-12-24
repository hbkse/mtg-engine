use crate::helpers::*;
use crate::ids::DEATH_MATCH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Death Match: Whenever a creature enters, that creature's controller may have target creature of their choice get -3/-3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DEATH_MATCH, "Death Match", "{3}{B}").with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::creature()),
            vec![TargetSpec::creature()],
            Effect::performed_by(
                PlayerRef::ControllerOf(That::Triggering),
                may(Effect::pump(0, -3, -3)),
            ),
        )
        .targets_chosen_by(PlayerRef::ControllerOf(That::Triggering))
        .with_text("Whenever a creature enters, that creature's controller may have target creature of their choice get -3/-3 until end of turn."),
    )
}
