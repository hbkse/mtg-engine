use crate::helpers::{count, creature_card_in_your_graveyard, creatures_you_control};
use crate::ids::WIGHT_OF_THE_RELIQUARY;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Wight of the Reliquary: Vigilance
// This creature gets +1/+1 for each creature card in your graveyard.
// {T}, Sacrifice another creature: Search your library for a land card, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WIGHT_OF_THE_RELIQUARY, "Wight of the Reliquary", "{B}{G}", &["Zombie", "Knight"], 2, 2)
        .with_keywords(&[Keyword::Vigilance])
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: count(creature_card_in_your_graveyard()),
            toughness: count(creature_card_in_your_graveyard()),
        }))
        .with_ability(
            Ability::activated(
                vec![
                    Cost::Tap,
                    Cost::SacrificeMatching(creatures_you_control().other()),
                ],
                vec![],
                Effect::search_library(
                    ObjectFilter::card_in_library().with_type(CardType::Land),
                    1,
                    CardDestination::BattlefieldTapped,
                ),
            )
            .with_text("{T}, Sacrifice another creature: Search your library for a land card, put it onto the battlefield tapped, then shuffle."),
        )
}
