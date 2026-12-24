use crate::helpers::*;
use crate::ids::WICKED_WOLF;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wicked Wolf: When this creature enters, it fights up to one target creature you don't control.
// Sacrifice a Food: Put a +1/+1 counter on this creature. It gains indestructible until end of turn. Tap it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WICKED_WOLF, "Wicked Wolf", "{2}{G}{G}", &["Wolf"], 3, 3)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(opponents_creature()).optional()],
                Effect::Fight {
                    a: Objects::This,
                    b: Objects::Target(0),
                },
            )
            .with_text("When this creature enters, it fights up to one target creature you don't control."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeMatching(
                    ObjectFilter::permanent().subtype("Food").you_control(),
                )],
                vec![],
                Effect::seq(vec![
                    Effect::plus_one_counters_on_self(1),
                    Effect::gain_keyword(Objects::This, Indestructible),
                    Effect::Tap(Objects::This),
                ]),
            )
            .with_text("Sacrifice a Food: Put a +1/+1 counter on this creature. It gains indestructible until end of turn. Tap it."),
        )
}
