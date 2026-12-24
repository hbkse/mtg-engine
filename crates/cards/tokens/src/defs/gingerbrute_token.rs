use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Haste;
use mtg_engine_core::ability::{Ability, Cost, Restriction};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::ObjectFilter;

/// A token that's a copy of the card Gingerbrute, its mana cost included
/// (rule 707.2).
pub fn token() -> CardDefinition {
    let mut token = creature("Gingerbrute", &[], &["Food", "Golem"], 1, 1)
        .also_type(CardType::Artifact)
        .with_keywords(&[Haste])
        .with_ability(
            Ability::activated(
                vec![Cost::Mana(ManaCost::parse("{1}").unwrap())],
                vec![],
                Effect::restrict(
                    Objects::This,
                    Restriction::CantBeBlockedBy(ObjectFilter::creature().without_keyword(Haste)),
                ),
            )
            .with_text(
                "{1}: This token can't be blocked this turn except by creatures with haste.",
            ),
        )
        .with_ability(crate::helpers::food_ability("token"));
    token.mana_cost = Some(ManaCost::parse("{1}").unwrap());
    token
}
