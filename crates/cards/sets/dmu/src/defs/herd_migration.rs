use crate::helpers::*;
use crate::ids::HERD_MIGRATION;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect, PlayerRef};

// Herd Migration: Domain — Create a 3/3 green Beast creature token for each basic land type among lands you control.
// {1}{G}, Discard this card: Search your library for a basic land card, reveal it, put it into your hand, then shuffle. You gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HERD_MIGRATION, "Herd Migration", "{6}{G}")
        .spell(
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("dmu", token_ids::BEAST_3_3_GREEN),
                domain(),
            ),
        )
        .with_ability(
            Ability::Activated(ActivatedAbility::new(
                vec![mana("{1}{G}"), Cost::DiscardThis],
                vec![],
                Effect::seq(vec![
                    search_basic_lands(1, CardDestination::Hand),
                    Effect::gain_life(3),
                ]),
            ))
            .with_text("{1}{G}, Discard this card: Search your library for a basic land card, reveal it, put it into your hand, then shuffle. You gain 3 life."),
        )
}
