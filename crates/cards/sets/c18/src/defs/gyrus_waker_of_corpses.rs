use crate::helpers::*;
use crate::ids::GYRUS_WAKER_OF_CORPSES;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::*;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;

// Gyrus, Waker of Corpses: Gyrus enters with a number of +1/+1 counters on it equal to the amount of mana spent to cast it.
// Whenever Gyrus attacks, you may exile target creature card with lesser power from your graveyard. If you do, create a token that's a copy of that card and that's tapped and attacking. Exile the token at end of combat.
pub fn card() -> CardDefinition {
    let gyrus_power = Amount::Quantity {
        of: Objects::This,
        what: Quantity::Power,
    };
    CardDefinition::creature(GYRUS_WAKER_OF_CORPSES, "Gyrus, Waker of Corpses", "{X}{B}{R}{G}", &["Hydra"], 0, 0)
        .legendary()
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: mana_spent_on(Objects::This),
            condition: None,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .with_type(CardType::Creature)
                        .max_power_amount(Amount::Plus(Box::new(gyrus_power), -1)),
                )],
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::exile(Objects::Target(0)).named("exiled"),
                        Effect::when(
                            Condition::AmountAtLeast {
                                amount: Amount::named("exiled"),
                                n: 1,
                            },
                            Effect::seq(vec![
                                // Rules 110.5b, 508.4: tapped and attacking,
                                // never declared.
                                Effect::CreateTokenCopies {
                                    of: Objects::named("exiled"),
                                    count: Amount::Fixed(1),
                                    extra: vec![],
                                    extra_subtypes: vec![],
                                    player: None,
                                    except: CopyExceptions::default(),
                                    tapped: true,
                                    attached_to: None,
                                }
                                .named("created"),
                                Effect::PutIntoCombatAttacking(Objects::named("created")),
                                // Rule 603.7c: that token.
                                Effect::delayed(
                                    DelayedAt::EndOfCombat,
                                    Effect::exile(Objects::named("created")),
                                ),
                            ]),
                        ),
                    ])),
                },
            )
            .with_text("Whenever Gyrus attacks, you may exile target creature card with lesser power from your graveyard. If you do, create a token that's a copy of that card and that's tapped and attacking. Exile the token at end of combat."),
        )
}
