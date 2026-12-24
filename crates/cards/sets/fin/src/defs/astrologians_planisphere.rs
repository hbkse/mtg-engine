use crate::helpers::*;
use crate::ids::ASTROLOGIANS_PLANISPHERE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Objects};
use mtg_engine_core::target::ObjectFilter;

// Astrologian's Planisphere: Job select (When this Equipment enters, create a 1/1 colorless Hero creature token, then attach this to it.)
// Equipped creature is a Wizard in addition to its other types and has "Whenever you cast a noncreature spell and whenever you draw your third card each turn, put a +1/+1 counter on this creature."
// Diana — Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(
        ASTROLOGIANS_PLANISPHERE,
        "Astrologian's Planisphere",
        "{1}{U}",
        "{2}",
    )
    .with_ability(Ability::job_select())
    .with_ability(becomes(CharacteristicChanges {
        add_subtypes: strings(&["Wizard"]),
        ..Default::default()
    }))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::casts(Who::You, noncreature_spell()),
                    Trigger::draws(Who::You, Some(3)),
                ]),
                vec![],
                plus_one_counter_on(Objects::This),
            )
            .with_text("Whenever you cast a noncreature spell and whenever you draw your third card each turn, put a +1/+1 counter on this creature."),
        ),
    }))
}
