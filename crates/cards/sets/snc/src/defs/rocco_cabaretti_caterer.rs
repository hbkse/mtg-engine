use crate::ids::ROCCO_CABARETTI_CATERER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Rocco, Cabaretti Caterer: When Rocco enters, if you cast it, you may search your library for a creature card with mana value X or less, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROCCO_CABARETTI_CATERER,
        "Rocco, Cabaretti Caterer",
        "{X}{R}{G}{W}",
        &["Elf", "Druid"],
        3,
        1,
    )
    .legendary()
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::YouCastIt,
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::search_library(
                    ObjectFilter::card_in_library()
                        .with_type(CardType::Creature)
                        .max_mana_value_amount(Amount::X),
                    1,
                    CardDestination::Battlefield,
                )),
            },
        )
        .with_text("When Rocco enters, if you cast it, you may search your library for a creature card with mana value X or less, put it onto the battlefield, then shuffle."),
    )
}
