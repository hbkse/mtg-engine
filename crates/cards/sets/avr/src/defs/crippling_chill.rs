use crate::ids::CRIPPLING_CHILL;

use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Crippling Chill: Tap target creature. It doesn't untap during its controller's next untap step.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CRIPPLING_CHILL, "Crippling Chill", "{2}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Tap(Objects::Target(0)),
            Effect::doesnt_untap_during_next_untap_step(Objects::Target(0), None),
            Effect::draw(1),
        ]),
    )
}
