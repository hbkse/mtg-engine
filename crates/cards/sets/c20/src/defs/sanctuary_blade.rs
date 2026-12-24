use crate::helpers::*;
use crate::ids::SANCTUARY_BLADE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Sanctuary Blade: As this Equipment becomes attached to a creature, choose a color.
// Equipped creature gets +2/+0 and has protection from the last chosen color.
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(SANCTUARY_BLADE, "Sanctuary Blade", "{2}", "{3}")
        // Rules 701.3a / 607.2d.
        .with_ability(Ability::as_becomes_attached_choose(
            ObjectFilter::creature(),
            EnterChoiceKind::Color,
        ))
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
        // Rule 702.16a: with no color chosen, from nothing.
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::ProtectionFrom(
                ObjectFilter::in_zone(FilterZone::Any).chosen_color(),
            )),
        }))
}
