use crate::ids::CHERISHED_HATCHLING;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::{ContinuousEffectKind, DelayedAt};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cherished Hatchling: When this creature dies, you may cast Dinosaur spells this turn as though they had flash, and whenever you cast a Dinosaur spell this turn, it gains "When this creature enters, you may have it fight another target creature."
pub fn card() -> CardDefinition {
    let dinosaur_spell = || ObjectFilter::spell().subtype("Dinosaur");
    CardDefinition::creature(
        CHERISHED_HATCHLING,
        "Cherished Hatchling",
        "{1}{G}",
        &["Dinosaur"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::seq(vec![
                Effect::grant_player_abilities(vec![Ability::Static(
                    StaticAbility::CastAsThoughFlash {
                        spells: dinosaur_spell(),
                    },
                )]),
                // Rule 603.7b: for the rest of the turn, once per spell;
                // 400.7a carries the grant over to the permanent it becomes.
                Effect::delayed(
                    DelayedAt::WheneverThisTurn(Box::new(Trigger::casts(
                        Who::You,
                        dinosaur_spell(),
                    ))),
                    Effect::Continuous {
                        what: Objects::Triggering,
                        kind: ContinuousEffectKind::GainAbility(Box::new(
                            Ability::triggered(
                                Trigger::this_enters(),
                                vec![TargetSpec::object(ObjectFilter::creature().other())],
                                Effect::Optional {
                                    effect: Box::new(Effect::Fight {
                                        a: Objects::This,
                                        b: Objects::Target(0),
                                    }),
                                },
                            )
                            .with_text("When this creature enters, you may have it fight another target creature."),
                        )),
                        until_end_of_turn: false,
                    },
                ),
            ]),
        )
        .with_text("When this creature dies, you may cast Dinosaur spells this turn as though they had flash, and whenever you cast a Dinosaur spell this turn, it gains \"When this creature enters, you may have it fight another target creature.\""),
    )
}
