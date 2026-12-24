use crate::helpers::*;
use crate::ids::ACADEMIC_PROBATION;
use mtg_engine_core::ability::{EnterChoiceKind, Restriction, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Academic Probation: Choose one —
// • Choose a nonland card name. Opponents can't cast spells with the chosen name until your next turn.
// • Choose target nonland permanent. Until your next turn, it can't attack or block, and its activated abilities can't be activated.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ACADEMIC_PROBATION, "Academic Probation", "{1}{W}")
        .with_subtypes(&["Lesson"])
        .modal(vec![
            (
                vec![],
                // Rules 608.2h / 611.2c: the name is fixed as the effect
                // begins.
                Effect::seq(vec![
                    Effect::ChooseCardName(EnterChoiceKind::NonlandCardName),
                    Effect::UntilYourNextTurn(Box::new(Effect::player_gets(
                        PlayerRef::EachOpponent,
                        StaticAbility::CantCast {
                            spells: ObjectFilter::spell().chosen_name(),
                            casters: Who::You,
                        },
                    ))),
                ]),
            ),
            (
                vec![TargetSpec::object(nonland_permanent())],
                // Rules 602.5 / 611.2a: mana abilities included.
                Effect::UntilYourNextTurn(Box::new(Effect::seq(vec![
                    Effect::restrict(Objects::Target(0), Restriction::CantAttackOrBlock),
                    Effect::restrict(
                        Objects::Target(0),
                        Restriction::abilities_cant_be_activated(),
                    ),
                ]))),
            ),
        ])
}
