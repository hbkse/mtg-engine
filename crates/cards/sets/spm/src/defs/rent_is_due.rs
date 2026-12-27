use crate::helpers::*;
use crate::ids::RENT_IS_DUE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Rent Is Due: At the beginning of your end step, you may tap two untapped creatures and/or Treasures you control. If you do, draw a card. Otherwise, sacrifice this enchantment.
pub fn card() -> CardDefinition {
    let tappable = ObjectFilter::permanent()
        .you_control()
        .tapped(false)
        .any_of(vec![
            ObjectFilter::creature(),
            ObjectFilter::permanent().subtype("Treasure"),
        ]);
    CardDefinition::enchantment(RENT_IS_DUE, "Rent Is Due", "{W}").with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::You),
            vec![],
            Effect::if_else(
                control_at_least(tappable.clone(), 2),
                Effect::ChoiceOf(vec![
                    Effect::seq(vec![
                        Effect::choose_objects(PlayerRef::Controller, tappable, 2).named("chosen"),
                        Effect::Tap(Objects::named("chosen")),
                        Effect::draw(1),
                    ]).worded("Tap two untapped creatures and/or Treasures you control and draw a card"),
                    Effect::sacrifice(Objects::This).worded("Sacrifice this enchantment"),
                ]),
                Effect::sacrifice(Objects::This),
            ),
        )
        .with_text("At the beginning of your end step, you may tap two untapped creatures and/or Treasures you control. If you do, draw a card. Otherwise, sacrifice this enchantment."),
    )
}
