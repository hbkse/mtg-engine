use crate::ids::OPHIDIAN;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Ophidian: Whenever this creature attacks and isn't blocked, you may draw a card. If you do, this creature assigns no combat damage this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(OPHIDIAN, "Ophidian", "{2}{U}", &["Snake"], 1, 3).with_ability(
        Ability::triggered(
            Trigger::AttacksAndIsntBlocked(ObjectFilter::attached_self()),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::draw(1),
                    Effect::restrict(Objects::This, Restriction::AssignsNoCombatDamage),
                ])),
            },
        )
        .with_text("Whenever this creature attacks and isn't blocked, you may draw a card. If you do, this creature assigns no combat damage this turn."),
    )
}
