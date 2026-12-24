use crate::helpers::*;
use crate::ids::ZELYON_SWORD;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Zelyon Sword: You may choose not to untap this artifact during your untap step.
// {3}, {T}: Target creature gets +2/+0 for as long as this artifact remains tapped.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ZELYON_SWORD, "Zelyon Sword", "{3}")
        .with_ability(Ability::Static(StaticAbility::MayChooseNotToUntap))
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::ForAsLongAs {
                    condition: ForAsLongAs::Matches {
                        what: Objects::This,
                        filter: ObjectFilter::permanent().tapped(true),
                    },
                    effect: Box::new(Effect::pump(0, 2, 0)),
                },
            )
            .with_text(
                "{3}, {T}: Target creature gets +2/+0 for as long as this artifact remains tapped.",
            ),
        )
}
