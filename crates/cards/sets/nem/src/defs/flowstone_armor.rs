use crate::helpers::*;
use crate::ids::FLOWSTONE_ARMOR;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Flowstone Armor: You may choose not to untap this artifact during your untap step.
// {3}, {T}: Target creature gets +1/-1 for as long as this artifact remains tapped.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(FLOWSTONE_ARMOR, "Flowstone Armor", "{3}")
        // Rule 502.3.
        .with_ability(Ability::Static(StaticAbility::MayChooseNotToUntap))
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap],
                vec![TargetSpec::creature()],
                // Rule 611.2b.
                Effect::ForAsLongAs {
                    condition: ForAsLongAs::Matches {
                        what: Objects::This,
                        filter: ObjectFilter::permanent().tapped(true),
                    },
                    effect: Box::new(Effect::pump(0, 1, -1)),
                },
            )
            .with_text(
                "{3}, {T}: Target creature gets +1/-1 for as long as this artifact remains tapped.",
            ),
        )
}
