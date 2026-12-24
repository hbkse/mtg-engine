use crate::helpers::*;
use crate::ids::SHATTERSKULL_SMASHING_SHATTERSKULL_THE_HAMMER_PASS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Shatterskull Smashing: Shatterskull Smashing deals X damage divided as you choose among up to two target creatures and/or planeswalkers. If X is 6 or more, Shatterskull Smashing deals twice X damage divided as you choose among them instead.
// // Shatterskull, the Hammer Pass: As this land enters, you may pay 3 life. If you don't, it enters tapped.
// {T}: Add {R}.
pub fn card() -> CardDefinition {
    // Rule 601.2d: the total divided is X, or twice X from six.
    let total = Amount::IfElse {
        condition: Box::new(Condition::AmountAtLeast {
            amount: Amount::X,
            n: 6,
        }),
        then: Box::new(Amount::Scaled(Box::new(Amount::X), 2)),
        otherwise: Box::new(Amount::X),
    };
    CardDefinition::sorcery(
        SHATTERSKULL_SMASHING_SHATTERSKULL_THE_HAMMER_PASS,
        "Shatterskull Smashing",
        "{X}{R}{R}",
    )
    .spell(
        vec![
            TargetSpec::object(creature_or_planeswalker())
                .divided_amount(total)
                .up_to(Amount::Fixed(2)),
        ],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::EachTarget,
            amount: Amount::Listings,
        },
    )
    .with_modal_back_face(
        CardDefinition::land(
            SHATTERSKULL_SMASHING_SHATTERSKULL_THE_HAMMER_PASS,
            "Shatterskull, the Hammer Pass",
        )
        .with_ability(Ability::as_enters_choose(
            EnterChoiceKind::PayLifeOrEnterTapped(3),
        ))
        .with_ability(Ability::tap_for_mana(ManaType::Red)),
    )
}
