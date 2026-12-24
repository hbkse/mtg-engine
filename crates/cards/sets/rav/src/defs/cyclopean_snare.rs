use crate::helpers::*;
use crate::ids::CYCLOPEAN_SNARE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Cyclopean Snare: {3}, {T}: Tap target creature, then return this artifact to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CYCLOPEAN_SNARE, "Cyclopean Snare", "{2}").with_ability(
        Ability::activated(
            vec![mana("{3}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::Tap(Objects::Target(0)),
                Effect::ReturnToHand(Objects::This),
            ]),
        )
        .with_text("{3}, {T}: Tap target creature, then return this artifact to its owner's hand."),
    )
}
