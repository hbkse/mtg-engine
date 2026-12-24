use crate::helpers::*;
use crate::ids::PATRIARCHS_BIDDING;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Patriarch's Bidding: Each player chooses a creature type. Each player returns all creature cards of a type chosen this way from their graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PATRIARCHS_BIDDING, "Patriarch's Bidding", "{3}{B}{B}").spell(
        vec![],
        Effect::seq(vec![
            // Rule 101.4: each player in turn order chooses.
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::ChosenBy {
                    chooser: PlayerRef::ThatPlayer,
                    effect: Box::new(Effect::ChooseCreatureType),
                }),
            },
            return_under_owners_control(Objects::Matching(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Creature)
                    .type_chosen_this_way(),
            )),
        ]),
    )
}
