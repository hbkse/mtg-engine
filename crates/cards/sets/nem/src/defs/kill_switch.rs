use crate::helpers::*;
use crate::ids::KILL_SWITCH;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Kill Switch: {2}, {T}: Tap all other artifacts. They don't untap during their controllers' untap steps for as long as this artifact remains tapped.
pub fn card() -> CardDefinition {
    let others = || {
        Objects::Matching(
            ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .other(),
        )
    };
    CardDefinition::artifact(KILL_SWITCH, "Kill Switch", "{3}").with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::Tap(others()),
                // Rule 611.2b.
                Effect::doesnt_untap_for_as_long_as(
                    others(),
                    Objects::This,
                    ObjectFilter::permanent().tapped(true),
                ),
            ]),
        )
        .with_text("{2}, {T}: Tap all other artifacts. They don't untap during their controllers' untap steps for as long as this artifact remains tapped."),
    )
}
