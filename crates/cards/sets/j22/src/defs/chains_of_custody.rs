use crate::helpers::*;
use crate::ids::CHAINS_OF_CUSTODY;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Chains of Custody: Enchant creature you control
// When this Aura enters, exile target nonland permanent an opponent controls until this Aura leaves the battlefield.
// Enchanted creature has ward {2}. (Whenever it becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(CHAINS_OF_CUSTODY, "Chains of Custody", "{2}{W}", creatures_you_control())
        .with_ability(Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(nonland_permanent().opponent_controls())],
            Effect::Exile { what: Objects::Target(0), until_source_leaves: true },
        ).with_text("When this Aura enters, exile target nonland permanent an opponent controls until this Aura leaves the battlefield."))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::ward("{2}", 0)),
        }))
}
