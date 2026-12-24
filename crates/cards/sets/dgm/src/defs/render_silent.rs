use crate::ids::RENDER_SILENT;
use mtg_engine_core::ability::{StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Render Silent: Counter target spell. Its controller can't cast spells this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RENDER_SILENT, "Render Silent", "{W}{U}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![
            Effect::counter(0),
            // Rule 101.2: "its controller", as it was on the stack.
            Effect::player_gets(
                PlayerRef::ControllerOfTarget(0),
                StaticAbility::CantCast {
                    spells: ObjectFilter::spell(),
                    casters: Who::You,
                },
            ),
        ]),
    )
}
