use crate::ids::RHINO_TERRIBLE_TRAMPLER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rhino, Terrible Trampler: Trample
// When Rhino enters, destroy target artifact or land. Distribute three +1/+1 counters among up to three other target creatures. They gain trample until end of turn.
pub fn card() -> CardDefinition {
    // "Other": neither Rhino nor the artifact or land.
    let others = || ObjectFilter::creature().other().other_than_target(0);
    CardDefinition::creature(RHINO_TERRIBLE_TRAMPLER, "Rhino, Terrible Trampler", "{4}{G}{G}", &["Human", "Villain"], 7, 6)
        .legendary()
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![
                    TargetSpec::object(
                        ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Land]),
                    ),
                    // Rules 115.6 / 601.2d: none, or each gets at least one.
                    TargetSpec::object(others())
                        .divided_among_up_to(3, 3)
                        .separate_word(),
                ],
                Effect::seq(vec![
                    Effect::Destroy(Objects::Target(0)),
                    // `EachTarget` includes the artifact or land, which gets
                    // none if it wasn't destroyed.
                    Effect::PutCounters {
                        on: Objects::EachTarget,
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::IfElse {
                            condition: Box::new(Condition::Matches {
                                what: Objects::Affected,
                                filter: ObjectFilter::permanent().other_than_target(0),
                            }),
                            then: Box::new(Amount::Listings),
                            otherwise: Box::new(Amount::Fixed(0)),
                        },
                    },
                    Effect::gain_keyword(
                        Objects::Matching(
                            ObjectFilter::creature()
                                .among(Objects::EachTarget)
                                .other_than_target(0),
                        ),
                        Keyword::Trample,
                    ),
                ]),
            )
            .with_text("When Rhino enters, destroy target artifact or land. Distribute three +1/+1 counters among up to three other target creatures. They gain trample until end of turn."),
        )
}
