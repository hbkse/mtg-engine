use crate::helpers::*;
use crate::ids::BREATH_OF_FURY;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Breath of Fury: Enchant creature you control
// When enchanted creature deals combat damage to a player, sacrifice it and attach this Aura to a creature you control. If you do, untap all creatures you control and after this phase, there is an additional combat phase.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        BREATH_OF_FURY,
        "Breath of Fury",
        "{2}{R}{R}",
        ObjectFilter::creature().you_control(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::seq(vec![
                // The creature is sacrificed first; the Aura then has
                // nothing to enchant until it's attached again.
                Effect::its_controller_sacrifices(Objects::Triggering),
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::creature().you_control(),
                    count: Amount::Fixed(1),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }
                .named("chosen"),
                // "If you do": the Aura was attached to a creature.
                Effect::when(
                    Condition::Matches {
                        what: Objects::named("chosen"),
                        filter: ObjectFilter::creature(),
                    },
                    Effect::seq(vec![
                        Effect::Attach {
                            what: Objects::This,
                            to: Objects::named("chosen"),
                        },
                        Effect::Untap(Objects::Matching(creatures_you_control())),
                        Effect::additional_combat_phase(),
                    ]),
                ),
            ]),
        )
        .with_text("When enchanted creature deals combat damage to a player, sacrifice it and attach this Aura to a creature you control. If you do, untap all creatures you control and after this phase, there is an additional combat phase."),
    )
}
