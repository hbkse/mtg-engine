use crate::ids::GLASS_CASKET;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Glass Casket: When this artifact enters, exile target creature an opponent controls with mana value 3 or less until this artifact leaves the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GLASS_CASKET, "Glass Casket", "{1}{W}").with_ability(
        // Rule 610.3.
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::creature().opponent_controls().max_mana_value(3),
            )],
            Effect::Exile {
                what: Objects::Target(0),
                until_source_leaves: true,
            },
        )
        .with_text("When this artifact enters, exile target creature an opponent controls with mana value 3 or less until this artifact leaves the battlefield."),
    )
}
