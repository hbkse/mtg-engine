use crate::helpers::*;
use crate::ids::RATCHET_FIELD_MEDIC_RATCHET_RESCUE_RACER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Ratchet, Field Medic: More Than Meets the Eye {1}{W} (You may cast this card converted for {1}{W}.)
// Lifelink
// Whenever you gain life, you may convert Ratchet. When you do, return target artifact card with mana value less than or equal to the amount of life you gained this turn from your graveyard to the battlefield tapped.
// Ratchet, Rescue Racer: Living metal (During your turn, this Vehicle is also a creature.)
// Lifelink
// Whenever one or more nontoken artifacts you control are put into a graveyard from the battlefield, convert Ratchet. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RATCHET_FIELD_MEDIC_RATCHET_RESCUE_RACER,
        "Ratchet, Field Medic",
        "{2}{W}",
        &["Robot"],
        2,
        4,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_ability(Ability::more_than_meets_the_eye("{1}{W}"))
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![],
            Effect::seq(vec![
                Effect::Optional {
                    effect: Box::new(Effect::Convert(Objects::This).named("converted")),
                },
                // Rule 603.12: it targets as the reflexive ability is put
                // on the stack.
                Effect::when(
                    Condition::Matches {
                        what: Objects::named("converted"),
                        filter: ObjectFilter::in_zone(FilterZone::Any),
                    },
                    Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::object(
                            ObjectFilter::card_in_graveyard()
                                .you_own()
                                .with_type(CardType::Artifact)
                                .max_mana_value_amount(Amount::life_gained_this_turn()),
                        )],
                        effect: Box::new(Effect::PutOntoBattlefield {
                            what: Objects::Target(0),
                            owner_controls: false,
                            under: None,
                            attached_to: None,
                            tapped: true,
                            counters: vec![],
                        }),
                    },
                ),
            ]),
        )
        .with_text("Whenever you gain life, you may convert Ratchet. When you do, return target artifact card with mana value less than or equal to the amount of life you gained this turn from your graveyard to the battlefield tapped."),
    )
    .with_back_face(
        CardDefinition::artifact(
            RATCHET_FIELD_MEDIC_RATCHET_RESCUE_RACER,
            "Ratchet, Rescue Racer",
            "",
        )
        .legendary()
        .with_subtypes(&["Vehicle"])
        .with_pt(1, 4)
        .with_color_indicator(&[Color::White])
        .with_ability(Ability::living_metal())
        .with_keywords(&[Keyword::Lifelink])
        .with_ability(
            Ability::triggered(
                Trigger::OneOrMore(EventFilter::dies(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .token(false)
                        .you_control(),
                )),
                vec![],
                Effect::Convert(Objects::This),
            )
            .with_text("Whenever one or more nontoken artifacts you control are put into a graveyard from the battlefield, convert Ratchet. This ability triggers only once each turn.")
            .triggers_only_once_each_turn(),
        ),
    )
}
