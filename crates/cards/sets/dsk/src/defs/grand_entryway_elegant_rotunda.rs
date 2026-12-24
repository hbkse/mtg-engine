use crate::helpers::*;
use crate::ids::GRAND_ENTRYWAY_ELEGANT_ROTUNDA;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects};
use mtg_engine_core::target::TargetSpec;

// Grand Entryway // Elegant Rotunda
// Grand Entryway: When you unlock this door, create a 1/1 white Glimmer enchantment creature token.
// (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
// Elegant Rotunda: When you unlock this door, put a +1/+1 counter on each of up to two target creatures.
// (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
pub fn card() -> CardDefinition {
    let id = GRAND_ENTRYWAY_ELEGANT_ROTUNDA;
    CardDefinition::room(
        id.clone(),
        CardDefinition::enchantment(id.clone(), "Grand Entryway", "{1}{W}")
            .with_subtypes(&["Room"])
            .with_ability(
                Ability::triggered(Trigger::unlocks_this_door(), vec![], create_glimmer())
                    .with_text("When you unlock this door, create a 1/1 white Glimmer enchantment creature token."),
            ),
        CardDefinition::enchantment(id, "Elegant Rotunda", "{2}{W}")
            .with_subtypes(&["Room"])
            .with_ability(
                Ability::triggered(
                    Trigger::unlocks_this_door(),
                    vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
                    plus_one_counter_on(Objects::EachTarget),
                )
                .with_text("When you unlock this door, put a +1/+1 counter on each of up to two target creatures."),
            ),
    )
}
