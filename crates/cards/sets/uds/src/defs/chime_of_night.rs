use crate::ids::CHIME_OF_NIGHT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Chime of Night: Enchant creature
// When this Aura is put into a graveyard from the battlefield, destroy target nonblack creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(CHIME_OF_NIGHT, "Chime of Night", "{1}{B}", ObjectFilter::creature())
.with_ability(Ability::triggered(Trigger::put_into_graveyard_from(ObjectFilter::attached_self(), FilterZone::Battlefield), vec![TargetSpec::object(ObjectFilter::creature().not_color(Color::Black))], Effect::Destroy(Objects::Target(0))).with_text("When this Aura is put into a graveyard from the battlefield, destroy target nonblack creature."))
}
