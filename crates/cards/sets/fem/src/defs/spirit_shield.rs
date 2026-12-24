use crate::helpers::*;
use crate::ids::SPIRIT_SHIELD;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Spirit Shield: You may choose not to untap this artifact during your untap step.
// {2}, {T}: Target creature gets +0/+2 for as long as this artifact remains tapped.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SPIRIT_SHIELD, "Spirit Shield", "{3}")
        .with_ability(Ability::Static(StaticAbility::MayChooseNotToUntap))
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::ForAsLongAs {
                    condition: ForAsLongAs::Matches {
                        what: Objects::This,
                        filter: ObjectFilter::permanent().tapped(true),
                    },
                    effect: Box::new(Effect::pump(0, 0, 2)),
                },
            )
            .with_text(
                "{2}, {T}: Target creature gets +0/+2 for as long as this artifact remains tapped.",
            ),
        )
}
