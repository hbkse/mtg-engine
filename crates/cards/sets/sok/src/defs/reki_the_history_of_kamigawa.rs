use crate::ids::REKI_THE_HISTORY_OF_KAMIGAWA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::Supertype;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Reki, the History of Kamigawa: Whenever you cast a legendary spell, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REKI_THE_HISTORY_OF_KAMIGAWA,
        "Reki, the History of Kamigawa",
        "{2}{G}",
        &["Human", "Shaman"],
        1,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::You,
                ObjectFilter::spell().supertype(Supertype::Legendary),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever you cast a legendary spell, draw a card."),
    )
}
