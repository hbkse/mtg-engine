use crate::helpers::*;
use crate::ids::THRAN_WEAPONRY;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects};
use mtg_engine_core::target::ObjectFilter;

// Thran Weaponry: Echo {4} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
// You may choose not to untap this artifact during your untap step.
// {2}, {T}: All creatures get +2/+2 for as long as this artifact remains tapped.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THRAN_WEAPONRY, "Thran Weaponry", "{4}")
        .with_ability(Ability::echo("{4}"))
        .with_ability(Ability::Static(StaticAbility::MayChooseNotToUntap))
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap],
                vec![],
                Effect::ForAsLongAs {
                    condition: ForAsLongAs::Matches {
                        what: Objects::This,
                        filter: ObjectFilter::permanent().tapped(true),
                    },
                    effect: Box::new(Effect::pump(
                        Objects::Matching(ObjectFilter::creature()),
                        2,
                        2,
                    )),
                },
            )
            .with_text(
                "{2}, {T}: All creatures get +2/+2 for as long as this artifact remains tapped.",
            ),
        )
}
