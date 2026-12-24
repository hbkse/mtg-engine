use crate::helpers::*;
use crate::ids::INVASION_OF_NEW_CAPENNA_HOLY_FRAZZLE_CANNON;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, Predicate, SharedQuality, TargetSpec};

// Invasion of New Capenna: (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's defeated, exile it, then cast it transformed.)
// When this Siege enters, you may sacrifice an artifact or creature. When you do, exile target artifact or creature an opponent controls.
// // Holy Frazzle-Cannon: Whenever equipped creature attacks, put a +1/+1 counter on that creature and each other creature you control that shares a creature type with it.
// Equip {1}
pub fn card() -> CardDefinition {
    CardDefinition::battle(
        INVASION_OF_NEW_CAPENNA_HOLY_FRAZZLE_CANNON,
        "Invasion of New Capenna",
        "{W}{B}",
        &["Siege"],
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Sacrifice {
                filter: artifact_or_creature().you_control(),
            },
            then: Some(Box::new(Effect::ReflexiveTrigger {
                targets: vec![TargetSpec::object(artifact_or_creature().opponent_controls())],
                effect: Box::new(Effect::exile(Objects::Target(0))),
            })),
            otherwise: None,
        })
        .with_text("When this Siege enters, you may sacrifice an artifact or creature. When you do, exile target artifact or creature an opponent controls."),
    )
    .with_back_face(
        CardDefinition::equipment(
            INVASION_OF_NEW_CAPENNA_HOLY_FRAZZLE_CANNON,
            "Holy Frazzle-Cannon",
            "",
            "{1}",
        )
        .with_color_indicator(&[Color::White, Color::Black])
        .with_ability(
            Ability::triggered(
                Trigger::attacks(ObjectFilter::attached()),
                vec![],
                Effect::seq(vec![
                    plus_one_counter(Objects::Triggering),
                    plus_one_counter(Objects::Matching(
                        creatures_you_control()
                            .other_than(Objects::Triggering)
                            .shares(
                                SharedQuality::CreatureType,
                                ObjectFilter::permanent()
                                    .with(Predicate::Is(Objects::Triggering)),
                            ),
                    )),
                ]),
            )
            .with_text("Whenever equipped creature attacks, put a +1/+1 counter on that creature and each other creature you control that shares a creature type with it."),
        ),
    )
}
