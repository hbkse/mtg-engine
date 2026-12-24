use crate::helpers::*;
use crate::ids::FAITHBOUND_JUDGE_SINNERS_JUDGMENT;
use mtg_engine_core::ability::{Ability, Instead, Keyword, ProposedEvent, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Faithbound Judge: Defender, flying, vigilance
// At the beginning of your upkeep, if this creature has two or fewer judgment counters on it, put a judgment counter on it.
// As long as this creature has three or more judgment counters on it, it can attack as though it didn't have defender.
// Disturb {5}{W}{W}
// // Sinner's Judgment: Enchant player
// At the beginning of your upkeep, put a judgment counter on this Aura. Then if there are three or more judgment counters on it, enchanted player loses the game.
// If Sinner's Judgment would be put into a graveyard from anywhere, exile it instead.
pub fn card() -> CardDefinition {
    let judgment = || CounterKind::Named("judgment".to_string());
    let judged = move |n: i32| Condition::AmountAtLeast {
        amount: Amount::Quantity {
            of: Objects::This,
            what: Quantity::Counters(CounterKind::Named("judgment".to_string())),
        },
        n,
    };
    CardDefinition::creature(
        FAITHBOUND_JUDGE_SINNERS_JUDGMENT,
        "Faithbound Judge",
        "{1}{W}{W}",
        &["Spirit", "Soldier"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Defender, Keyword::Flying, Keyword::Vigilance])
    .with_ability(
        Ability::triggered_if(
            Trigger::your_upkeep(),
            Condition::Not(Box::new(judged(3))),
            vec![],
            put_counters(Objects::This, judgment(), 1),
        )
        .with_text("At the beginning of your upkeep, if this creature has two or fewer judgment counters on it, put a judgment counter on it."),
    )
    .with_ability(Ability::as_long_as(
        judged(3),
        StaticAbility::AttackAsThoughNoDefender {
            filter: ObjectFilter::attached_self(),
        },
    ))
    .with_ability(Ability::disturb("{5}{W}{W}"))
    .with_back_face(
        CardDefinition::aura_enchanting_player(
            FAITHBOUND_JUDGE_SINNERS_JUDGMENT,
            "Sinner's Judgment",
            "",
            ControllerFilter::Any,
        )
        .with_subtypes(&["Aura", "Curse"])
        .with_color_indicator(&[Color::White])
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::seq(vec![
                    put_counters(Objects::This, judgment(), 1),
                    Effect::when(
                        judged(3),
                        Effect::LoseGame {
                            player: PlayerRef::EnchantedPlayer,
                        },
                    ),
                ]),
            )
            .with_text("At the beginning of your upkeep, put a judgment counter on this Aura. Then if there are three or more judgment counters on it, enchanted player loses the game."),
        )
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::PutIntoGraveyard {
                what: ObjectFilter::in_zone(FilterZone::Any).this(),
            },
            instead: Instead::Exile,
        })),
    )
}
