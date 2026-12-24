use crate::helpers::*;
use crate::ids::VALOR;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Valor: First strike
// As long as this card is in your graveyard and you control a Plains, creatures you control have first strike.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VALOR, "Valor", "{3}{W}", &["Incarnation"], 2, 2)
        .with_keywords(&[Keyword::FirstStrike])
        // Rule 113.6b: the static works from the graveyard (and only
        // there).
        .with_ability(Ability::as_long_as(
            Condition::All(vec![
                Condition::this_card_in_your_graveyard(),
                you_control_one(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .subtype("Plains"),
                ),
            ]),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::creature().you_control(),
                ability: Box::new(Ability::Keyword(Keyword::FirstStrike)),
            },
        ))
}
