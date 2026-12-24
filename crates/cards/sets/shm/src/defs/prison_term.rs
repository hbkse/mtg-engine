use crate::helpers::*;
use crate::ids::PRISON_TERM;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Prison Term: Enchant creature
// Enchanted creature can't attack or block, and its activated abilities can't be activated.
// Whenever a creature an opponent controls enters, you may attach this Aura to that creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(PRISON_TERM, "Prison Term", "{1}{W}{W}", ObjectFilter::creature())
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::CantAttackOrBlock,
        }))
        // Mana abilities included (rule 602.5).
        .with_ability(Ability::Static(StaticAbility::cant_be_activated(
            ObjectFilter::attached(),
        )))
        .with_ability(
            Ability::triggered(
                Trigger::enters(opponents_creature()),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::Attach {
                        what: Objects::This,
                        to: Objects::Triggering,
                    }),
                },
            )
            .with_text(
                "Whenever a creature an opponent controls enters, you may attach this Aura to that creature.",
            ),
        )
}
