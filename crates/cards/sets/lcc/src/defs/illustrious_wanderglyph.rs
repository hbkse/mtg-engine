use crate::helpers::*;
use crate::ids::ILLUSTRIOUS_WANDERGLYPH;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect};
use mtg_engine_core::target::Predicate;
use mtg_engine_core::turn::Step;

// Illustrious Wanderglyph: Ascend (If you control ten or more permanents, you get the city's blessing for the rest of the game.)
// Other artifact creatures you control get +2/+2 as long as you have the city's blessing.
// At the beginning of each upkeep, create a 1/1 colorless Gnome artifact creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ILLUSTRIOUS_WANDERGLYPH,
        "Illustrious Wanderglyph",
        "{4}{W}",
        &["Golem"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::ascend())
    .with_ability(Ability::as_long_as(
        Condition::citys_blessing(),
        StaticAbility::ModifyPowerToughness {
            filter: creatures_you_control()
                .with(Predicate::Type(vec![CardType::Artifact]))
                .other(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(2),
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::Any),
            vec![],
            Effect::create_tokens(token("lcc", token_ids::GNOME), 1),
        )
        .with_text("At the beginning of each upkeep, create a 1/1 colorless Gnome artifact creature token."),
    )
}
