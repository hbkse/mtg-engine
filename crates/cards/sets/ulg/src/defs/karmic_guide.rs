use crate::helpers::*;
use crate::ids::KARMIC_GUIDE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Karmic Guide: Flying, protection from black
// Echo {3}{W}{W} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
// When this creature enters, return target creature card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KARMIC_GUIDE, "Karmic Guide", "{3}{W}{W}", &["Angel", "Spirit"], 2, 2)
.with_keywords(&[Keyword::Flying]).with_ability(Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).color(Color::Black)))
.with_ability(Ability::echo("{3}{W}{W}"))
.with_ability(Ability::triggered(Trigger::this_enters(), vec![TargetSpec::object(creature_card_in_your_graveyard())], Effect::PutOntoBattlefield { what: Objects::Target(0), owner_controls: false, under: None, attached_to: None, tapped: false, counters: vec![] }).with_text("When this creature enters, return target creature card from your graveyard to the battlefield."))
}
