use crate::ids::DOC_OCKS_TENTACLES;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Doc Ock's Tentacles: Whenever a creature you control with mana value 5 or greater enters, you may attach this Equipment to it.
// Equipped creature gets +4/+4.
// Equip {5}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(DOC_OCKS_TENTACLES, "Doc Ock's Tentacles", "{1}", "{5}")
        .with_ability(
            Ability::triggered(
                Trigger::enters(ObjectFilter::creature().you_control().min_mana_value(5)),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::Attach {
                        what: Objects::This,
                        to: Objects::Triggering,
                    }),
                },
            )
            .with_text("Whenever a creature you control with mana value 5 or greater enters, you may attach this Equipment to it."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 4, 4))
}
