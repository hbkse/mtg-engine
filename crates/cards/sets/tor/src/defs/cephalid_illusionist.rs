use crate::helpers::*;
use crate::ids::CEPHALID_ILLUSIONIST;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageShield, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cephalid Illusionist: Whenever this creature becomes the target of a spell or ability, mill three cards.
// {2}{U}, {T}: Prevent all combat damage that would be dealt to and dealt by target creature you control this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CEPHALID_ILLUSIONIST, "Cephalid Illusionist", "{1}{U}", &["Octopus", "Wizard"], 1, 1)
    .with_ability(Ability::triggered(Trigger::targeted(ObjectFilter::attached_self(), Who::Any), vec![], Effect::Mill { player: PlayerRef::Controller, count: Amount::Fixed(3) }).with_text("Whenever this creature becomes the target of a spell or ability, mill three cards."))
    .with_ability(Ability::activated(vec![mana("{2}{U}"), Cost::Tap], vec![TargetSpec::object(creatures_you_control())], Effect::seq(vec![
  DamageShield::to(DamageTo::Target(0)).combat().effect(),
  DamageShield::dealt_by(Objects::Target(0)).combat().effect(),
  ])).with_text("{2}{U}, {T}: Prevent all combat damage that would be dealt to and dealt by target creature you control this turn."))
}
