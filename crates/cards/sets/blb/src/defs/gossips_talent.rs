use crate::helpers::*;
use crate::ids::GOSSIPS_TALENT;
use mtg_engine_core::ability::{Ability, DamageRecipient, Restriction, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Gossip's Talent: (Gain the next level as a sorcery to add its ability.)
// Whenever a creature you control enters, surveil 1.
// {1}{U}: Level 2
// Whenever you attack, target attacking creature with power 3 or less can't be blocked this turn.
// {3}{U}: Level 3
// Whenever a creature you control deals combat damage to a player, you may exile it, then return it to the battlefield under its owner's control.
pub fn card() -> CardDefinition {
    CardDefinition::class(GOSSIPS_TALENT, "Gossip's Talent", "{1}{U}")
        .with_ability(
            Ability::triggered(
                Trigger::enters(creatures_you_control()),
                vec![],
                Effect::surveil(1),
            )
            .with_text("Whenever a creature you control enters, surveil 1."),
        )
        .class_level(
            2,
            "{1}{U}",
            vec![
                Ability::triggered(
                    Trigger::attack(Who::You, 1),
                    vec![TargetSpec::object(
                        ObjectFilter::creature().attacking().max_power(3),
                    )],
                    Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
                )
                .with_text("Whenever you attack, target attacking creature with power 3 or less can't be blocked this turn."),
            ],
        )
        .class_level(
            3,
            "{3}{U}",
            vec![
                Ability::triggered(
                    Trigger::deals_damage(
                        creatures_you_control(),
                        Some(true),
                        DamageRecipient::Player(Who::Any),
                    ),
                    vec![],
                    Effect::Optional {
                        effect: Box::new(Effect::seq(vec![
                            Effect::exile(Objects::Triggering).named("exiled"),
                            Effect::PutOntoBattlefield {
                                what: Objects::named("exiled"),
                                owner_controls: true,
                                under: None,
                                attached_to: None,
                                tapped: false,
                                counters: vec![],
                            },
                        ])),
                    },
                )
                .with_text("Whenever a creature you control deals combat damage to a player, you may exile it, then return it to the battlefield under its owner's control."),
            ],
        )
}
