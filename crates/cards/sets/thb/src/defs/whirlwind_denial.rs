use crate::helpers::*;
use crate::ids::WHIRLWIND_DENIAL;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Whirlwind Denial: For each spell and ability your opponents control, counter it unless its controller pays {4}.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WHIRLWIND_DENIAL, "Whirlwind Denial", "{2}{U}").spell(
        vec![],
        // Rules 118.12 / 101.4: each controller decides for each of theirs,
        // then the unpaid ones are countered together.
        Effect::counter_all(
            Some(ObjectFilter::spell().opponent_controls()),
            Some(Who::Opponent),
        )
        .unless_pays(ResolutionCost::Mana {
            mana: cost("{4}"),
            life: 0,
        }),
    )
}
