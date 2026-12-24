use crate::helpers::*;
use crate::ids::SPLIT_THE_SPOILS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, CardSource, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, TargetSpec};

// Split the Spoils: Exile up to five target permanent cards from your graveyard and separate them into two piles. An opponent chooses one of those piles. Put that pile into your hand and the other into your graveyard. (Piles can be empty.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SPLIT_THE_SPOILS, "Split the Spoils", "{2}{G}").spell(
        vec![
            TargetSpec::object(permanent_card(FilterZone::Graveyard).you_own())
                .up_to(Amount::Fixed(5)),
        ],
        Effect::seq(vec![
            Effect::exile(Objects::EachTarget).named("exiled"),
            // Rule 700.3: a pile may be empty.
            Effect::separate_piles(
                CardSource::Those(Objects::named("exiled")),
                PlayerRef::EachOpponent,
                CardDestination::Hand,
                CardDestination::Graveyard,
            ),
        ]),
    )
}
