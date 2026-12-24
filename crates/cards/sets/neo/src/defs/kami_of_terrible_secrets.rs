use crate::helpers::*;
use crate::ids::KAMI_OF_TERRIBLE_SECRETS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Kami of Terrible Secrets: When this creature enters, if you control an artifact and an enchantment, you draw a card and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KAMI_OF_TERRIBLE_SECRETS,
        "Kami of Terrible Secrets",
        "{3}{B}",
        &["Spirit"],
        3,
        4,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::All(vec![
                control_at_least(ObjectFilter::permanent().with_type(CardType::Artifact), 1),
                control_at_least(ObjectFilter::permanent().with_type(CardType::Enchantment), 1),
            ]),
            vec![],
            Effect::seq(vec![Effect::draw(1), Effect::gain_life(1)]),
        )
        .with_text("When this creature enters, if you control an artifact and an enchantment, you draw a card and you gain 1 life."),
    )
}
