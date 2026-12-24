use crate::ids::SNAKE_UMBRA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::*;

// Snake Umbra: Enchant creature
// Enchanted creature gets +1/+1 and has "Whenever this creature deals damage to an opponent, you may draw a card."
// Umbra armor (If enchanted creature would be destroyed, instead remove all damage from it and destroy this Aura.)
pub fn card() -> CardDefinition {
    let draw = Ability::triggered(
        Trigger::On(
            EventFilter::new(EventKind::DamageDealt)
                .source(ObjectFilter::attached_self())
                .with(EventPredicate::Player(Who::Opponent)),
        ),
        vec![],
        Effect::Optional {
            effect: Box::new(Effect::draw(1)),
        },
    )
    .with_text("Whenever this creature deals damage to an opponent, you may draw a card.");
    CardDefinition::aura(
        SNAKE_UMBRA,
        "Snake Umbra",
        "{2}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(draw),
    }))
    .with_ability(Ability::umbra_armor())
}
