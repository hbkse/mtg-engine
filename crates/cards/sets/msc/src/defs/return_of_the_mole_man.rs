use crate::helpers::*;
use crate::ids::RETURN_OF_THE_MOLE_MAN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::FilterZone;

// Return of the Mole Man: Landfall — Whenever a land you control enters, you may mill two cards.
// {5}{G}, Sacrifice this enchantment: Create X 1/1 green Minion creature tokens named Moloid, where X is the number of permanent cards in your graveyard. The tokens have "Whenever this token attacks, you may mill a card." Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(RETURN_OF_THE_MOLE_MAN, "Return of the Mole Man", "{1}{G}")
        .with_ability(
            Ability::triggered(
                landfall(),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::Mill {
                        player: PlayerRef::Controller,
                        count: Amount::Fixed(2),
                    }),
                },
            )
            .with_text("Landfall — Whenever a land you control enters, you may mill two cards."),
        )
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{5}{G}"), Cost::SacrificeThis],
                vec![],
                // Rule 608.2h: X counted as it resolves, this card included.
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("msc", token_ids::MOLOID),
                    count(permanent_card(FilterZone::Graveyard).you_own()),
                ),
            )
            .with_text("{5}{G}, Sacrifice this enchantment: Create X 1/1 green Minion creature tokens named Moloid, where X is the number of permanent cards in your graveyard. The tokens have \"Whenever this token attacks, you may mill a card.\" Activate only as a sorcery."),
        )
}
