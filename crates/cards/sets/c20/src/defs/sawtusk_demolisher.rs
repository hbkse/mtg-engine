use crate::helpers::*;
use crate::ids::SAWTUSK_DEMOLISHER;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sawtusk Demolisher: Mutate {3}{G} (If you cast this spell for its mutate cost, put it over or under target non-Human creature you own. They mutate into the creature on top plus all abilities from under it.)
// Trample
// Whenever this creature mutates, destroy target noncreature permanent. Its controller creates a 3/3 green Beast creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAWTUSK_DEMOLISHER,
        "Sawtusk Demolisher",
        "{4}{G}{G}",
        &["Beast"],
        6,
        6,
    )
    .mutate("{3}{G}")
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::this_mutates(),
            vec![TargetSpec::object(
                ObjectFilter::permanent().not_type(CardType::Creature),
            )],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                Effect::create_tokens_for(
                    PlayerRef::ControllerOfTarget(0),
                    token("c20", token_ids::BEAST_3_3_GREEN),
                    Amount::Fixed(1),
                ),
            ]),
        )
        .with_text("Whenever this creature mutates, destroy target noncreature permanent. Its controller creates a 3/3 green Beast creature token."),
    )
}
