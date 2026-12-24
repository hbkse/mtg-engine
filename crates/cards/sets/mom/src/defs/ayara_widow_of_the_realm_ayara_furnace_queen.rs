use crate::helpers::*;
use crate::ids::AYARA_WIDOW_OF_THE_REALM_AYARA_FURNACE_QUEEN;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Ayara, Widow of the Realm: {T}, Sacrifice another creature or artifact: Ayara deals X damage to target opponent or battle and you gain X life, where X is the sacrificed permanent's mana value.
// {5}{R/P}: Transform Ayara. Activate only as a sorcery. ({R/P} can be paid with either {R} or 2 life.)
// // Ayara, Furnace Queen: At the beginning of combat on your turn, return up to one target artifact or creature card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    let sacrificed_mana_value = || Amount::Quantity {
        of: Objects::PermanentsPaidForCost,
        what: Quantity::ManaValue,
    };
    CardDefinition::creature(
        AYARA_WIDOW_OF_THE_REALM_AYARA_FURNACE_QUEEN,
        "Ayara, Widow of the Realm",
        "{1}{B}{B}",
        &["Elf", "Noble"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::SacrificeMatching(artifact_or_creature().you_control().other()),
            ],
            vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
                TargetFilter::Player(mtg_engine_core::target::ControllerFilter::Opponent),
                TargetFilter::Object(ObjectFilter::permanent().with_type(CardType::Battle)),
            ]))],
            Effect::seq(vec![
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: sacrificed_mana_value(),
                },
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: sacrificed_mana_value(),
                },
            ]),
        )
        .with_text("{T}, Sacrifice another creature or artifact: Ayara deals X damage to target opponent or battle and you gain X life, where X is the sacrificed permanent's mana value."),
    )
    .with_ability(transform_ability(
        "{5}{R/P}",
        "{5}{R/P}: Transform Ayara. Activate only as a sorcery.",
    ))
    .with_back_face(
        CardDefinition::creature(
            AYARA_WIDOW_OF_THE_REALM_AYARA_FURNACE_QUEEN,
            "Ayara, Furnace Queen",
            "",
            &["Phyrexian", "Elf", "Noble"],
            4,
            4,
        )
        .legendary()
        .with_color_indicator(&[Color::Black, Color::Red])
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .any_type(&[CardType::Artifact, CardType::Creature])
                        .you_control(),
                )
                .optional()],
                Effect::seq(vec![
                    Effect::PutOntoBattlefield {
                        what: Objects::Target(0),
                        owner_controls: false,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    }.named("entered"),
                    gains_keyword_indefinitely(Objects::named("entered"), Keyword::Haste),
                    Effect::delayed(DelayedAt::NextEndStep, Effect::exile(Objects::named("entered"))),
                ]),
            )
            .with_text("At the beginning of combat on your turn, return up to one target artifact or creature card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step."),
        ),
    )
}
