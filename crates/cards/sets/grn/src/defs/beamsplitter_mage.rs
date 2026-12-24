use crate::helpers::*;
use crate::ids::BEAMSPLITTER_MAGE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate};

// Beamsplitter Mage: Whenever you cast an instant or sorcery spell that targets only this creature, if you control one or more other creatures that spell could target, choose one of those creatures. Copy that spell. The copy targets the chosen creature.
pub fn card() -> CardDefinition {
    // Rules 115.1 / 707.10e.
    let could_target = || {
        ObjectFilter::creature()
            .you_control()
            .other()
            .could_be_targeted_by(
                ObjectFilter::in_zone(FilterZone::Stack).with(Predicate::Is(Objects::Triggering)),
            )
    };
    CardDefinition::creature(
        BEAMSPLITTER_MAGE,
        "Beamsplitter Mage",
        "{U}{R}",
        &["Vedalken", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered_if(
            // Rule 115.9c: it targets only this creature.
            Trigger::casts(
                Who::You,
                ObjectFilter::spell()
                    .any_type(&[CardType::Instant, CardType::Sorcery])
                    .targets_only(ObjectFilter::attached_self()),
            ),
            Condition::AmountAtLeast {
                amount: count(could_target()),
                n: 1,
            },
            vec![],
            Effect::seq(vec![
                Effect::choose_objects(PlayerRef::Controller, could_target(), 1).named("chosen"),
                Effect::copy_spell_targeting(Objects::Triggering, Objects::named("chosen")),
            ]),
        )
        .with_text("Whenever you cast an instant or sorcery spell that targets only this creature, if you control one or more other creatures that spell could target, choose one of those creatures. Copy that spell. The copy targets the chosen creature."),
    )
}
