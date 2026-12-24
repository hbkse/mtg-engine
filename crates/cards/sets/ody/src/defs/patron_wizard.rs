use crate::helpers::*;
use crate::ids::PATRON_WIZARD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Patron Wizard: Tap an untapped Wizard you control: Counter target spell unless its controller pays {1}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PATRON_WIZARD, "Patron Wizard", "{U}{U}{U}", &["Human", "Wizard"], 2, 2)
    .with_ability(Ability::activated(vec![Cost::tap_matching(ObjectFilter::permanent().subtype("Wizard").you_control(), 1)], vec![TargetSpec::spell()], unless_paid(PlayerRef::ControllerOfTarget(0), mana_to_pay("{1}"), Effect::counter(0))).with_text("Tap an untapped Wizard you control: Counter target spell unless its controller pays {1}."))
}
