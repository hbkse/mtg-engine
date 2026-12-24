use crate::helpers::*;
use crate::ids::CODE_OF_CONSTRAINT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Code of Constraint: Target creature gets -4/-0 until end of turn.
// Draw a card.
// Addendum — If you cast this spell during your main phase, tap that creature and it doesn't untap during its controller's next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CODE_OF_CONSTRAINT, "Code of Constraint", "{2}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, -4, 0),
            Effect::draw(1),
            Effect::when(
                addendum(),
                Effect::seq(vec![
                    Effect::Tap(Objects::Target(0)),
                    Effect::doesnt_untap_during_next_untap_step(Objects::Target(0), None),
                ]),
            ),
        ]),
    )
}
