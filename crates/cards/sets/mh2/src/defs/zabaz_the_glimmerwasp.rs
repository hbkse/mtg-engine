use crate::helpers::*;
use crate::ids::ZABAZ_THE_GLIMMERWASP;
use mtg_engine_core::ability::{
    Ability, Instead, Keyword, KeywordAbility, ProposedEvent, StaticAbility, Who,
};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Zabaz, the Glimmerwasp: Modular 1
// If a modular triggered ability would put one or more +1/+1 counters on a creature you control, that many plus one +1/+1 counters are put on it instead.
// {R}: Destroy target artifact you control.
// {W}: Zabaz gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZABAZ_THE_GLIMMERWASP,
        "Zabaz, the Glimmerwasp",
        "{1}",
        &["Insect"],
        0,
        0,
    )
    .legendary()
    .also_type(CardType::Artifact)
    .modular(1)
    // Rule 702.43a: whoever controls the modular ability.
    .with_ability(Ability::Static(StaticAbility::Conditional {
        condition: Condition::ResolvingTriggeredAbilityOf(KeywordAbility::Modular),
        ability: Box::new(StaticAbility::Replace {
            event: ProposedEvent::counters_put(
                creatures_you_control(),
                Some(CounterKind::PlusOnePlusOne),
                Who::Any,
            ),
            instead: Instead::Plus(Amount::Fixed(1)),
        }),
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{R}")],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control(),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{R}: Destroy target artifact you control."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Flying),
        )
        .with_text("{W}: Zabaz gains flying until end of turn."),
    )
}
