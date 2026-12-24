use crate::ids::BOLDWYR_HEAVYWEIGHTS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Boldwyr Heavyweights: Trample
// When this creature enters, each opponent may search their library for a creature card and put it onto the battlefield. Then each player who searched their library this way shuffles.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BOLDWYR_HEAVYWEIGHTS, "Boldwyr Heavyweights", "{2}{R}{R}", &["Giant", "Warrior"], 8, 8)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                // Each player who searched shuffles (a search they decline
                // doesn't shuffle).
                Effect::ForEachPlayer {
                    players: PlayerRef::EachOpponent,
                    effect: Box::new(Effect::Optional {
                        effect: Box::new(Effect::search_library(
                            ObjectFilter::card_in_library().with_type(CardType::Creature),
                            1,
                            CardDestination::Battlefield,
                        )),
                    }),
                },
            )
            .with_text("When this creature enters, each opponent may search their library for a creature card and put it onto the battlefield. Then each player who searched their library this way shuffles."),
        )
}
