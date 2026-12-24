use crate::ids::THE_SERIEMA;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// The Seriema: When The Seriema enters, search your library for a legendary creature card, reveal it, put it into your hand, then shuffle.
// Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 7+.)
// 7+ | Flying
// Other tapped legendary creatures you control have indestructible.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THE_SERIEMA, "The Seriema", "{1}{W}{W}")
        .legendary()
        .with_subtypes(&["Spacecraft"])
        .with_pt(5, 5)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::search_library(ObjectFilter::card_in_library() .supertype(Supertype::Legendary) .with_type(CardType::Creature), 1, CardDestination::Hand),
            )
            .with_text("When The Seriema enters, search your library for a legendary creature card, reveal it, put it into your hand, then shuffle."),
        )
        .with_ability(Ability::station())
        // Every line after "7+ |" belongs to that striation (rule 722.4).
        .station_symbol(
            7,
            vec![
                Ability::Keyword(Keyword::Flying),
                Ability::grant(
                    ObjectFilter::creature()
                        .you_control()
                        .other()
                        .tapped(true)
                        .supertype(Supertype::Legendary),
                    Keyword::Indestructible,
                ),
            ],
            true,
        )
}
