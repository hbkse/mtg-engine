use crate::helpers::*;
use crate::ids::MORBID_BLOOM;
use crate::token_ids;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Morbid Bloom: Exile target creature card from a graveyard, then create X 1/1 green Saproling creature tokens, where X is the exiled card's toughness.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MORBID_BLOOM, "Morbid Bloom", "{4}{B}{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
        )],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)),
            // Rule 400.7j: the target is now the exiled card.
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("gpt", token_ids::SAPROLING),
                Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::Toughness,
                },
            ),
        ]),
    )
}
