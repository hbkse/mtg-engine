use crate::ids::KNOCKOUT_BLOW;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Knockout Blow: This spell costs {2} less to cast if it targets a red creature.
// Knockout Blow deals 4 damage to target attacking or blocking creature and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(KNOCKOUT_BLOW, "Knockout Blow", "{2}{W}")
        .with_ability(Ability::CostsLess {
            amount: 2,
            per: None,
            condition: Some(Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::in_zone(FilterZone::Any).color(Color::Red),
            }),
        })
        .spell(
            vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
            Effect::seq(vec![Effect::damage(4, 0), Effect::gain_life(2)]),
        )
}
