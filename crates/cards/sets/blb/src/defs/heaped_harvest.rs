use crate::helpers::*;
use crate::ids::HEAPED_HARVEST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Heaped Harvest: When this artifact enters and when you sacrifice it, you may search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
// {2}, {T}, Sacrifice this artifact: You gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(HEAPED_HARVEST, "Heaped Harvest", "{2}{G}")
        .with_subtypes(&["Food"])
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::this_enters(),
                    Trigger::sacrificed(ObjectFilter::attached_self()),
                ]),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::Search {
                        shuffle: true,
                        filter: ObjectFilter::basic_land_card_in_library(),
                        max: Amount::Fixed(1),
                        together: vec![],
                        destination: CardDestination::BattlefieldTapped,
                    }),
                },
            )
            .with_text("When this artifact enters and when you sacrifice it, you may search your library for a basic land card, put it onto the battlefield tapped, then shuffle."),
        )
        .with_ability(food_ability("artifact"))
}
