use crate::ids::SPOROCYST;
use mtg_engine_core::ability::{Ability, Keyword::Defender, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Sporocyst: Ravenous (This creature enters with X +1/+1 counters on it. If X is 5 or more, draw a card when it enters.)
// Defender
// Spore Chimney — When this creature enters, search your library for up to X basic land cards, put them onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SPOROCYST, "Sporocyst", "{X}{X}{G}", &["Tyranid"], 0, 0)
        .ravenous()
        .with_keywords(&[Defender])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::Search {
                    shuffle: true,
                    filter: ObjectFilter::basic_land_card_in_library(),
                    max: Amount::X,
                    together: vec![],
                    destination: CardDestination::BattlefieldTapped,
                },
            )
            .with_text("Spore Chimney — When this creature enters, search your library for up to X basic land cards, put them onto the battlefield tapped, then shuffle."),
        )
}
