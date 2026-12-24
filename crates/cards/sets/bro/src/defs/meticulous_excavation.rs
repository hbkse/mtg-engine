use crate::helpers::*;
use crate::ids::METICULOUS_EXCAVATION;
use mtg_engine_core::ability::{Ability, ActivatedAbility, KeywordAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Meticulous Excavation: {2}{W}: Return target permanent you control to its owner's hand. If it has unearth, instead exile it, then return that card to its owner's hand. Activate only during your turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(METICULOUS_EXCAVATION, "Meticulous Excavation", "{W}")
        .with_ability(
            Ability::Activated(ActivatedAbility {
                condition: Some(Condition::YourTurn),
                ..ActivatedAbility::new(
                    vec![mana("{2}{W}")],
                    vec![TargetSpec::permanent().you_control()],
                    // Rule 702.84a: unearth, its own or granted. Exiled
                    // first, an unearthed permanent's "exile it instead"
                    // has nothing to replace, and the card returns to hand
                    // from exile (400.7: a new object).
                    Effect::if_else(
                        Condition::Matches {
                            what: Objects::Target(0),
                            filter: ObjectFilter::permanent()
                                .with_keyword_ability(KeywordAbility::Unearth, true),
                        },
                        Effect::seq(vec![
                            Effect::exile(Objects::Target(0)).named("exiled"),
                            Effect::ReturnToHand(Objects::named("exiled")),
                        ]),
                        Effect::ReturnToHand(Objects::Target(0)),
                    ),
                )
            })
            .with_text("{2}{W}: Return target permanent you control to its owner's hand. If it has unearth, instead exile it, then return that card to its owner's hand. Activate only during your turn."),
        )
}
