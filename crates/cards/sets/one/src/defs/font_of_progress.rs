use crate::helpers::*;
use crate::ids::FONT_OF_PROGRESS;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Font of Progress: This artifact enters with two oil counters on it.
// {3}, {T}: Target player mills X cards, where X is the number of oil counters on this artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(FONT_OF_PROGRESS, "Font of Progress", "{U}")
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: oil(),
            count: Amount::Fixed(2),
            condition: None,
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap],
                vec![TargetSpec::player()],
                Effect::Mill {
                    player: PlayerRef::Target(0),
                    count: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(oil()),
                    },
                },
            )
            .with_text("{3}, {T}: Target player mills X cards, where X is the number of oil counters on this artifact."),
        )
}
