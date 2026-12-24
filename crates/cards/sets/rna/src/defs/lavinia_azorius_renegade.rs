use crate::helpers::*;
use crate::ids::LAVINIA_AZORIUS_RENEGADE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
// Lavinia, Azorius Renegade: Each opponent can't cast noncreature spells with mana value greater than the number of lands that player controls.
// Whenever an opponent casts a spell, if no mana was spent to cast it, counter that spell.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LAVINIA_AZORIUS_RENEGADE,
        "Lavinia, Azorius Renegade",
        "{W}{U}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::CantCast {
        spells: ObjectFilter::spell()
            .not_type(CardType::Creature)
            .with(Predicate::ManaValueAmount {
                min: Some(Box::new(Amount::Plus(
                    Box::new(count(
                        ObjectFilter::permanent()
                            .with_type(CardType::Land)
                            .controlled_by(ControllerFilter::Opponent),
                    )),
                    1,
                ))),
                max: None,
            }),
        casters: Who::Opponent,
    }))
    .with_ability(
        Ability::triggered_if(
            Trigger::casts(Who::Opponent, ObjectFilter::spell()),
            Condition::AmountEquals {
                amount: Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::ManaSpentToCast,
                },
                n: 0,
            },
            vec![],
            Effect::counter(Objects::Triggering),
        )
        .with_text("Whenever an opponent casts a spell, if no mana was spent to cast it, counter that spell."),
    )
}
