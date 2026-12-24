use crate::helpers::*;
use crate::ids::CALMWATER_MENTOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Calmwater Mentor: When this creature enters, you may search your library for up to two creature cards with power 2 or less, reveal them, put them into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CALMWATER_MENTOR, "Calmwater Mentor", "{2}{W}{W}", &["Seal", "Monk"], 3, 2)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::Search {
                        shuffle: true,
                        filter: ObjectFilter::card_in_library()
                            .with_type(CardType::Creature)
                            .max_power(2),
                        max: Amount::Fixed(2),
                        together: vec![],
                        destination: CardDestination::Hand,
                    }),
                },
            )
            .with_text("When this creature enters, you may search your library for up to two creature cards with power 2 or less, reveal them, put them into your hand, then shuffle."),
        )
}
