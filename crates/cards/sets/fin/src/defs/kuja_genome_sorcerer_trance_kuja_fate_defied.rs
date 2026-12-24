use crate::helpers::*;
use crate::ids::KUJA_GENOME_SORCERER_TRANCE_KUJA_FATE_DEFIED;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Kuja, Genome Sorcerer: At the beginning of your end step, create a tapped 0/1 black Wizard creature token with "Whenever you cast a noncreature spell, this token deals 1 damage to each opponent." Then if you control four or more Wizards, transform Kuja.
// // Trance Kuja, Fate Defied: Flare Star — If a Wizard you control would deal damage to a permanent or player, it deals double that damage instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KUJA_GENOME_SORCERER_TRANCE_KUJA_FATE_DEFIED,
        "Kuja, Genome Sorcerer",
        "{2}{B}{R}",
        &["Human", "Mutant", "Wizard"],
        3,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::seq(vec![
                Effect::CreateTokens {
                    player: PlayerRef::Controller,
                    token: Box::new(token("fin", token_ids::WIZARD_0_1_BLACK)),
                    count: Amount::Fixed(1),
                    tapped: true,
                    counters: vec![],
                    attached_to: None,
                },
                Effect::when(
                    control_at_least(ObjectFilter::permanent().subtype("Wizard"), 4),
                    Effect::Transform(Objects::This),
                ),
            ]),
        )
        .with_text("At the beginning of your end step, create a tapped 0/1 black Wizard creature token with \"Whenever you cast a noncreature spell, this token deals 1 damage to each opponent.\" Then if you control four or more Wizards, transform Kuja."),
    )
    .with_back_face(
        CardDefinition::creature(
            KUJA_GENOME_SORCERER_TRANCE_KUJA_FATE_DEFIED,
            "Trance Kuja, Fate Defied",
            "",
            &["Avatar", "Wizard"],
            4,
            6,
        )
        .legendary()
        .with_color_indicator(&[Color::Black, Color::Red])
        // Rule 614.1a: a doubling replacement, for damage to a permanent or player.
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::DamageDealt {
                source: ObjectFilter::in_zone(FilterZone::Any)
                    .subtype("Wizard")
                    .you_control(),
                opponents_only: false,
                to_player: None,
                combat: None,
                to: None,
            },
            instead: Instead::Double,
        })),
    )
}
