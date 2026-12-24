use crate::ids::ELFHAME_SANCTUARY;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Elfhame Sanctuary: At the beginning of your upkeep, you may search your library for a basic land card, reveal that card, put it into your hand, then shuffle. If you do, you skip your draw step this turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ELFHAME_SANCTUARY, "Elfhame Sanctuary", "{1}{G}").with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            // Rule 118.12b: "if you do" asks whether you chose to
            // search, not whether you found a card.
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::search_library(ObjectFilter::basic_land_card_in_library(), 1, CardDestination::Hand),
                    // Rule 614.10 / 500.11: skip this turn's draw step only; a
                    // second Sanctuary doesn't skip next turn's too.
                    Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::SkipStep {
                        who: Who::You,
                        step: Step::Draw,
                    })]),
                ])),
            },
        )
        .with_text("At the beginning of your upkeep, you may search your library for a basic land card, reveal that card, put it into your hand, then shuffle. If you do, you skip your draw step this turn."),
    )
}
