use crate::helpers::*;
use crate::ids::VAULT_11_VOTERS_DILEMMA;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::mechanics::vote::VotesFor;
use mtg_engine_core::target::ObjectFilter;

// Vault 11: Voter's Dilemma: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — For each opponent, you create a 1/1 white Human Soldier creature token.
// II, III — Each player secretly votes for up to one creature, then those votes are revealed. If no creature got votes, each player draws a card. Otherwise, destroy each creature with the most votes or tied for most votes.
pub fn card() -> CardDefinition {
    CardDefinition::saga(
        VAULT_11_VOTERS_DILEMMA,
        "Vault 11: Voter's Dilemma",
        "{2}{W}{B}",
    )
    .with_ability(
        Ability::chapter(
            &[1],
            vec![],
            // One opponent, in a two-player game.
            Effect::create_tokens(token("pip", token_ids::HUMAN_SOLDIER_1_1_WHITE), 1),
        )
        .with_text("I — For each opponent, you create a 1/1 white Human Soldier creature token."),
    )
    .with_ability(
        Ability::chapter(
            &[2, 3],
            vec![],
            Effect::seq(vec![
                Effect::vote_for_up_to_one(ObjectFilter::creature()).secretly(),
                Effect::if_else(
                    Condition::AmountAtLeast {
                        amount: Amount::Votes(VotesFor::Most),
                        n: 1,
                    },
                    Effect::Destroy(Objects::MostVoted),
                    Effect::DrawCards {
                        player: PlayerRef::EachPlayer,
                        count: Amount::Fixed(1),
                    },
                ),
            ]),
        )
        .with_text("II, III — Each player secretly votes for up to one creature, then those votes are revealed. If no creature got votes, each player draws a card. Otherwise, destroy each creature with the most votes or tied for most votes."),
    )
}
