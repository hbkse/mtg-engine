use crate::helpers::*;
use crate::ids::JIANG_YANGGU;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Jiang Yanggu: +1: Target creature gets +2/+2 until end of turn.
// −1: If you don't control a creature named Mowu, create Mowu, a legendary 3/3 green Dog creature token.
// −5: Until end of turn, target creature gains trample and gets +X/+X, where X is the number of lands you control.
pub fn card() -> CardDefinition {
    let lands = || {
        count(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        )
    };
    CardDefinition::planeswalker(JIANG_YANGGU, "Jiang Yanggu", "{4}{G}", "Yanggu", 4)
        .legendary()
        .with_ability(
            Ability::loyalty(1, vec![TargetSpec::creature()], Effect::pump(0, 2, 2))
                .with_text("+1: Target creature gets +2/+2 until end of turn."),
        )
        .with_ability(
            Ability::loyalty(
                -1,
                vec![],
                Effect::If {
                    condition: Condition::Not(Box::new(control_at_least(
                        ObjectFilter::creature().named("Mowu"),
                        1,
                    ))),
                    then: Box::new(Effect::create_tokens(token("gs1", token_ids::MOWU), 1)),
                    otherwise: None,
                },
            )
            .with_text("−1: If you don't control a creature named Mowu, create Mowu, a legendary 3/3 green Dog creature token."),
        )
        .with_ability(
            Ability::loyalty(
                -5,
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
                    Effect::Pump {
                        what: Objects::Target(0),
                        power: lands(),
                        toughness: lands(),
                    },
                ]),
            )
            .with_text("−5: Until end of turn, target creature gains trample and gets +X/+X, where X is the number of lands you control."),
        )
}
