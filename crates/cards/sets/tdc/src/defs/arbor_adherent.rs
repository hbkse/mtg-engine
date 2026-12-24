use crate::helpers::*;
use crate::ids::ARBOR_ADHERENT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, ManaProduce, Objects};

// Arbor Adherent: {T}: Add one mana of any color.
// {T}: Add X mana of any one color, where X is the greatest toughness among other creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARBOR_ADHERENT,
        "Arbor Adherent",
        "{3}{G}",
        &["Dog", "Druid"],
        2,
        4,
    )
    .with_ability(Ability::tap_for_mana_of_choice(&ANY_COLOR))
    .with_ability(tap_mana_ability(Effect::produce(
        ManaProduce::ChoiceCounted {
            options: all_colors(),
            count: Amount::Aggregate {
                over: Objects::Matching(creatures_you_control().other()),
                what: Aggregate::GreatestToughness,
            },
        },
    )))
}
