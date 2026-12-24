use crate::helpers::*;
use crate::ids::VOLCANIC_OFFERING;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Volcanic Offering: Destroy target nonbasic land you don't control and target nonbasic land of an opponent's choice you don't control.
// Volcanic Offering deals 7 damage to target creature you don't control and 7 damage to target creature of an opponent's choice you don't control.
pub fn card() -> CardDefinition {
    let not_yours = |filter: ObjectFilter| {
        TargetSpec::object(filter.with(Predicate::Not(Box::new(Predicate::Controller(
            ControllerFilter::You,
        )))))
    };
    let nonbasic = || {
        not_yours(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .not_supertype(Supertype::Basic),
        )
    };
    let is_target = |i| ObjectFilter::permanent().with(Predicate::IsTarget(i));
    CardDefinition::instant(VOLCANIC_OFFERING, "Volcanic Offering", "{4}{R}").spell(
        // Ruling: the opponent may choose the same land or creature.
        vec![
            nonbasic(),
            nonbasic().of_an_opponents_choice().separate_word(),
            not_yours(ObjectFilter::creature()).separate_word(),
            not_yours(ObjectFilter::creature())
                .of_an_opponents_choice()
                .separate_word(),
        ],
        Effect::seq(vec![
            Effect::Destroy(Objects::Matching(
                ObjectFilter::permanent().any_of(vec![is_target(0), is_target(1)]),
            )),
            Effect::damage_at_once(
                Objects::This,
                vec![
                    (DamageTo::Target(2), Amount::Fixed(7)),
                    (DamageTo::Target(3), Amount::Fixed(7)),
                ],
            ),
        ]),
    )
}
