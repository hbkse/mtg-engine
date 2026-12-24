use crate::ids::SNOWFALL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::*;

// Snowfall: Cumulative upkeep {U} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// Whenever an Island is tapped for mana, its controller may add an additional {U}. If that Island is snow, its controller may add an additional {U}{U} instead. Spend this mana only to pay cumulative upkeep costs.
pub fn card() -> CardDefinition {
    let add = |n: usize| Effect::ProduceMana {
        mana: ManaProduce::Fixed(vec![ManaType::Blue; n]),
        restriction: Some(ManaRestriction::only_cumulative_upkeep()),
        rider: None,
        persistent: false,
    };
    CardDefinition::enchantment(SNOWFALL, "Snowfall", "{2}{U}")
        .with_ability(Ability::cumulative_upkeep("{U}"))
        .with_ability(
            // Rule 605.1b: a triggered mana ability; "its controller" is the
            // Island's.
            Ability::triggered(
                Trigger::TappedForMana(ObjectFilter::permanent().subtype("Island")),
                vec![],
                Effect::ForEachPlayer {
                    players: PlayerRef::ControllerOf(That::Triggering),
                    effect: Box::new(Effect::Optional {
                        effect: Box::new(Effect::if_else(
                            Condition::Matches {
                                what: Objects::Triggering,
                                filter: ObjectFilter::permanent().supertype(Supertype::Snow),
                            },
                            add(2),
                            add(1),
                        )),
                    }),
                },
            )
            .with_text("Whenever an Island is tapped for mana, its controller may add an additional {U}. If that Island is snow, its controller may add an additional {U}{U} instead. Spend this mana only to pay cumulative upkeep costs."),
        )
}
