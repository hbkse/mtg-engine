use crate::helpers::*;
use crate::ids::MOURNERS_SHIELD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::DamageShield;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::SharedQuality;
use mtg_engine_core::target::TargetSpec;

// Mourner's Shield: Imprint — When this artifact enters, you may exile target card from a graveyard.
// {2}, {T}: Prevent all damage that would be dealt this turn by a source of your choice that shares a color with the exiled card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MOURNERS_SHIELD, "Mourner's Shield", "{4}")
.with_ability(Ability::triggered(Trigger::this_enters(), vec![TargetSpec::object(ObjectFilter::card_in_graveyard())], Effect::Optional {
                effect: Box::new(Effect::ExileWithSource(Objects::Target(0))),
            }).with_text("Imprint — When this artifact enters, you may exile target card from a graveyard."))
.with_ability(Ability::activated(vec![mana("{2}"), Cost::Tap], vec![], DamageShield::dealt_by(Objects::This).from_chosen_source(ObjectFilter::in_zone(FilterZone::Any).shares(SharedQuality::Color, ObjectFilter::card_in_exile().exiled_with_source()))).with_text("{2}, {T}: Prevent all damage that would be dealt this turn by a source of your choice that shares a color with the exiled card."))
}
