use crate::helpers::*;
use crate::ids::MORNSONG_ARIA;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Mornsong Aria: Players can't draw cards or gain life.
// At the beginning of each player's draw step, that player loses 3 life, searches their library for a card, puts it into their hand, then shuffles.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MORNSONG_ARIA, "Mornsong Aria", "{1}{B}{B}")
        .legendary()
        .with_ability(Ability::Static(StaticAbility::cant_draw(Who::Any)))
        .with_ability(Ability::Static(StaticAbility::cant_gain_life(Who::Any)))
        .with_ability(
            // "That player": the player whose draw step began.
            Ability::triggered(
                Trigger::step_begins(Step::Draw, Who::Any),
                vec![],
                Effect::seq(vec![
                    lose(3, PlayerRef::Triggering),
                    Effect::ChooseCards {
                        chooser: PlayerRef::Triggering,
                        from: CardSource::Library,
                        filter: ObjectFilter::card_in_library(),
                        // Rule 701.23d: a search for just "a card" finds
                        // one if the library has any.
                        min: 1,
                        max: 1,
                        destination: CardDestination::Hand,
                        rest: RestDestination::ShuffleLibrary,
                        together: vec![],
                    },
                ]),
            )
            .with_text("At the beginning of each player's draw step, that player loses 3 life, searches their library for a card, puts it into their hand, then shuffles."),
        )
}
