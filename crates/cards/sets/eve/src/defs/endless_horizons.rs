use crate::ids::ENDLESS_HORIZONS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Endless Horizons: When this enchantment enters, search your library for any number of Plains cards, exile them, then shuffle.
// At the beginning of your upkeep, you may put a card you own exiled with this enchantment into your hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ENDLESS_HORIZONS, "Endless Horizons", "{3}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                // Rule 607.2a: linked to the upkeep ability.
                Effect::search_library(
                    ObjectFilter::card_in_library().subtype("Plains"),
                    u32::MAX,
                    CardDestination::ExileWithSource,
                ),
            )
            .with_text("When this enchantment enters, search your library for any number of Plains cards, exile them, then shuffle."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::choose_objects(
                            PlayerRef::Controller,
                            ObjectFilter::card_in_exile().exiled_with_source().you_own(),
                            1,
                        ).named("chosen"),
                        Effect::ReturnToHand(Objects::named("chosen")),
                    ])),
                },
            )
            .with_text("At the beginning of your upkeep, you may put a card you own exiled with this enchantment into your hand."),
        )
}
