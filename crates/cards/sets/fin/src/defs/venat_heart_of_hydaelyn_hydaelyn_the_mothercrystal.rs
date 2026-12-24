use crate::helpers::*;
use crate::ids::VENAT_HEART_OF_HYDAELYN_HYDAELYN_THE_MOTHERCRYSTAL;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Indestructible, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Venat, Heart of Hydaelyn: Whenever you cast a legendary spell, draw a card. This ability triggers only once each turn.
// Hero's Sundering — {7}, {T}: Exile target nonland permanent. Transform Venat. Activate only as a sorcery.
// // Hydaelyn, the Mothercrystal: Indestructible
// Blessing of Light — At the beginning of combat on your turn, put a +1/+1 counter on another target creature you control. Until your next turn, it gains indestructible. If that creature is legendary, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VENAT_HEART_OF_HYDAELYN_HYDAELYN_THE_MOTHERCRYSTAL,
        "Venat, Heart of Hydaelyn",
        "{1}{W}{W}",
        &["Elder", "Wizard"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::casts(
                Who::You,
                ObjectFilter::spell().supertype(Supertype::Legendary),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever you cast a legendary spell, draw a card. This ability triggers only once each turn."),
    )
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{7}"), Cost::Tap],
            vec![TargetSpec::object(nonland_permanent())],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)),
                Effect::Transform(Objects::This),
            ]),
        )
        .with_text("Hero's Sundering — {7}, {T}: Exile target nonland permanent. Transform Venat. Activate only as a sorcery."),
    )
    .with_back_face(
        CardDefinition::creature(
            VENAT_HEART_OF_HYDAELYN_HYDAELYN_THE_MOTHERCRYSTAL,
            "Hydaelyn, the Mothercrystal",
            "",
            &["God"],
            4,
            4,
        )
        .legendary()
        .with_color_indicator(&[Color::White])
        .with_keywords(&[Indestructible])
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![TargetSpec::creature().you_control().other()],
                Effect::seq(vec![
                    put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 1),
                    Effect::UntilYourNextTurn(Box::new(Effect::gain_keyword(
                        Objects::Target(0),
                        Indestructible,
                    ))),
                    Effect::when(
                        Condition::Matches {
                            what: Objects::Target(0),
                            filter: ObjectFilter::creature().supertype(Supertype::Legendary),
                        },
                        Effect::draw(1),
                    ),
                ]),
            )
            .with_text("Blessing of Light — At the beginning of combat on your turn, put a +1/+1 counter on another target creature you control. Until your next turn, it gains indestructible. If that creature is legendary, draw a card."),
        ),
    )
}
