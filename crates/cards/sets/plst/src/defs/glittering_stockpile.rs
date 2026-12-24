use crate::helpers::*;
use crate::ids::GLITTERING_STOCKPILE;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects, Quantity};
use mtg_engine_core::mana::ManaType;

// Glittering Stockpile: {T}: Add {R}. Put a stash counter on this artifact.
// {T}, Sacrifice this artifact: Add X mana of any one color, where X is the number of stash counters on this artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GLITTERING_STOCKPILE, "Glittering Stockpile", "{2}{R}")
        .with_subtypes(&["Treasure"])
        .with_ability(mana_ability(
            vec![Cost::Tap],
            Effect::seq(vec![
                Effect::add_mana(ManaType::Red),
                put_counters(Objects::This, named("stash"), 1),
            ]),
        ))
        .with_ability(mana_ability(
            vec![Cost::Tap, Cost::SacrificeThis],
            Effect::produce(ManaProduce::ChoiceCounted {
                options: all_colors(),
                count: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Counters(named("stash")),
                },
            }),
        ))
}
