use crate::helpers::*;
use crate::ids::BURIED_IN_THE_GARDEN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Buried in the Garden: Enchant land
// When this Aura enters, exile target nonland permanent you don't control until this Aura leaves the battlefield.
// Whenever enchanted land is tapped for mana, its controller adds an additional one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        BURIED_IN_THE_GARDEN,
        "Buried in the Garden",
        "{2}{G}{W}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(nonland_permanent().opponent_controls())],
            Effect::Exile {
                what: Objects::Target(0),
                until_source_leaves: true,
            },
        )
        .with_text("When this Aura enters, exile target nonland permanent you don't control until this Aura leaves the battlefield."),
    )
    .with_ability(additional_mana_of_any_color())
}
