use crate::helpers::*;
use crate::ids::GRIM_SERVANT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Grim Servant: Menace
// When this creature enters, search your library for a card with mana value less than or equal to your devotion to black, reveal it, put it into your hand, then shuffle. You lose 3 life. (Each {B} in the mana costs of permanents you control counts toward your devotion to black.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(GRIM_SERVANT, "Grim Servant", "{3}{B}", &["Zombie", "Warlock"], 3, 2)
        .with_keywords(&[Keyword::Menace])
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                // Devotion is counted as the search happens (608.2h).
                Effect::search_library(
                    ObjectFilter::card_in_library()
                        .max_mana_value_amount(Amount::Devotion(vec![Color::Black])),
                    1,
                    CardDestination::Hand,
                ),
                lose(3, PlayerRef::Controller),
            ]))
            .with_text("When this creature enters, search your library for a card with mana value less than or equal to your devotion to black, reveal it, put it into your hand, then shuffle. You lose 3 life."),
        )
}
