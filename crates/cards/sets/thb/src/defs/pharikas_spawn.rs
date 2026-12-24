use crate::ids::PHARIKAS_SPAWN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Pharika's Spawn: Escape—{5}{B}, Exile three other cards from your graveyard. (You may cast this card from your graveyard for its escape cost.)
// This creature escapes with two +1/+1 counters on it. When it enters this way, each opponent sacrifices a non-Gorgon creature of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PHARIKAS_SPAWN, "Pharika's Spawn", "{3}{B}", &["Gorgon"], 3, 4)
        .with_ability(Ability::escape("{5}{B}", 3))
        .with_ability(Ability::escapes_with_counters(CounterKind::PlusOnePlusOne, 2))
        // Rules 702.138c / 603.11: "when it enters this way" is entering
        // having escaped.
        .with_ability(
            Ability::triggered(
                Trigger::While {
                    trigger: Box::new(Trigger::this_enters()),
                    condition: Condition::escaped(),
                },
                vec![],
                Effect::PlayerSacrifices {
                    player: PlayerRef::EachOpponent,
                    filter: ObjectFilter::creature().not_subtype("Gorgon"),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("When it enters this way, each opponent sacrifices a non-Gorgon creature of their choice."),
        )
}
