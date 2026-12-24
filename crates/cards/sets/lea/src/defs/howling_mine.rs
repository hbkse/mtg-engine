use crate::ids::HOWLING_MINE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Howling Mine: At the beginning of each player's draw step, if this artifact is untapped, that player draws an additional card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(HOWLING_MINE, "Howling Mine", "{2}").with_ability(
        // Rule 603.4: an intervening "if" clause.
        Ability::triggered_if(
            Trigger::step_begins(Step::Draw, Who::Any),
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::attached_self().tapped(false),
            },
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Triggering,
                count: Amount::Fixed(1),
            },
        )
        .with_text("At the beginning of each player's draw step, if this artifact is untapped, that player draws an additional card."),
    )
}
