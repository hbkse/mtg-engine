use crate::helpers::*;
use crate::ids::YUNA_HOPE_OF_SPIRA;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Yuna, Hope of Spira: During your turn, Yuna and enchantment creatures you control have trample, lifelink, and ward {2}.
// At the beginning of your end step, return up to one target enchantment card from your graveyard to the battlefield with a finality counter on it. (If a permanent with a finality counter on it would be put into a graveyard from the battlefield, exile it instead.)
pub fn card() -> CardDefinition {
    // Yuna, and the creatures that are also enchantments (both types).
    let affected = || {
        creatures_you_control().any_of(vec![
            ObjectFilter::attached_self(),
            ObjectFilter::permanent().with(Predicate::Type(vec![CardType::Enchantment])),
        ])
    };
    let grant = |ability: Ability| {
        self_static(
            Condition::YourTurn,
            StaticAbility::GrantAbility {
                filter: affected(),
                ability: Box::new(ability),
            },
        )
    };
    CardDefinition::creature(
        YUNA_HOPE_OF_SPIRA,
        "Yuna, Hope of Spira",
        "{3}{G}{W}",
        &["Human", "Cleric"],
        3,
        5,
    )
    .legendary()
    .with_ability(grant(Ability::Keyword(Keyword::Trample)))
    .with_ability(grant(Ability::Keyword(Keyword::Lifelink)))
    .with_ability(grant(Ability::ward("{2}", 0)))
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_type(CardType::Enchantment),
            )
            .optional()],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                tapped: false,
                counters: vec![(CounterKind::finality(), 1.into())],
                under: None,
                attached_to: None,
            },
        )
        .with_text("At the beginning of your end step, return up to one target enchantment card from your graveyard to the battlefield with a finality counter on it. (If a permanent with a finality counter on it would be put into a graveyard from the battlefield, exile it instead.)"),
    )
}
