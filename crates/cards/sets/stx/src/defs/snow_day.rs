use crate::helpers::*;
use crate::ids::SNOW_DAY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Snow Day: Tap up to two target creatures. Those creatures don't untap during their controller's next untap step.
// Draw two cards, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SNOW_DAY, "Snow Day", "{4}{U}{U}").spell(
        vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
        Effect::seq(vec![
            Effect::Tap(Objects::EachTarget),
            Effect::doesnt_untap_during_next_untap_step(Objects::EachTarget, None),
            Effect::draw(2),
            discard(1),
        ]),
    )
}
