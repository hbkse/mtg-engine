use crate::helpers::*;
use crate::ids::FLOODGATE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Floodgate: Defender
// When this creature has flying, sacrifice it.
// When this creature leaves the battlefield, it deals damage to each nonblue creature without flying equal to half the number of Islands you control, rounded down.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FLOODGATE, "Floodgate", "{3}{U}", &["Wall"], 0, 5)
        .with_keywords(&[Keyword::Defender])
        .with_ability(
            Ability::triggered(
                Trigger::State(Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::permanent().with_keyword(Keyword::Flying),
                }),
                vec![],
                Effect::sacrifice(Objects::Matching(ObjectFilter::attached_self())),
            )
            .with_text("When this creature has flying, sacrifice it."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_leaves(),
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Each(
                        ObjectFilter::creature()
                            .not_color(Color::Blue)
                            .without_keyword(Keyword::Flying),
                    ),
                    amount: Amount::Half {
                        of: Box::new(count(
                            ObjectFilter::permanent()
                                .with_type(CardType::Land)
                                .subtype("Island")
                                .you_control(),
                        )),
                        round_up: false,
                    },
                },
            )
            .with_text("When this creature leaves the battlefield, it deals damage to each nonblue creature without flying equal to half the number of Islands you control, rounded down."),
        )
}
