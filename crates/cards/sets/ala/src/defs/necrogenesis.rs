use crate::helpers::*;
use crate::ids::NECROGENESIS;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Necrogenesis: {2}: Exile target creature card from a graveyard. Create a 1/1 green Saproling creature token.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(NECROGENESIS, "Necrogenesis", "{B}{G}").with_ability(
        Ability::activated(
            vec![mana("{2}")],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
            )],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)),
                Effect::create_tokens(token("ala", token_ids::SAPROLING), 1),
            ]),
        )
        .with_text("{2}: Exile target creature card from a graveyard. Create a 1/1 green Saproling creature token."),
    )
}
