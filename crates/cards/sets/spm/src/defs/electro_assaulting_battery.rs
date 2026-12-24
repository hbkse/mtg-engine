use crate::ids::ELECTRO_ASSAULTING_BATTERY;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::{ManaCost, ManaType};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Electro, Assaulting Battery: Flying
// You don't lose unspent red mana as steps and phases end.
// Whenever you cast an instant or sorcery spell, add {R}.
// When Electro leaves the battlefield, you may pay {X}. When you do, he deals X damage to target player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELECTRO_ASSAULTING_BATTERY,
        "Electro, Assaulting Battery",
        "{1}{R}{R}",
        &["Human", "Villain"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::KeepUnspentMana {
        mana: Some(ManaType::Red),
        who: Who::You,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(
                ObjectFilter::spell().any_type(&[CardType::Instant, CardType::Sorcery]),
            ),
            vec![],
            Effect::add_mana(ManaType::Red),
        )
        .with_text("Whenever you cast an instant or sorcery spell, add {R}."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_leaves(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: ManaCost::parse("{X}").expect("a mana cost"),
                    life: 0,
                },
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::player()],
                    effect: Box::new(Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Target(0),
                        amount: Amount::X,
                    }),
                })),
                otherwise: None,
            },
        )
        .with_text("When Electro leaves the battlefield, you may pay {X}. When you do, he deals X damage to target player."),
    )
}
