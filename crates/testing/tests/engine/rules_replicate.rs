//! Replicate (rule 702.56): an optional additional cost paid any number
//! of times; the spell is copied once for each time.

use crate::cards::ids::BEAR_CUB;
use crate::common::*;

use mtg_engine::*;

/// "Replicate {1}. Shock deals 1 damage to any target" for {0}.
fn zap(replicate: bool) -> CardDefinition {
    let c = CardDefinition::instant(OracleId::new("test-zap"), "Zap", "{R}")
        .spell(vec![TargetSpec::any_target()], Effect::damage(1, 0));
    if replicate {
        c.with_ability(Ability::replicate("{1}"))
    } else {
        c
    }
}

fn replicated(instance: usize, times: u32) -> Payment {
    let mut p = Payment::from_pool();
    p.additional = vec![AdditionalCost::Replicate { instance, times }];
    p
}

fn cast_zap(s: &GameState, times: u32) -> Result<GameState, InvalidAction> {
    let id = s.find_in_hand_named(P0, "Zap").unwrap();
    cast_from(s, P0, id, vec![Target::Player(P1)], replicated(0, times))
}

/// Rule 702.56a: paid twice, the cast trigger copies it twice; the copies
/// may target anew (here they keep the target).
#[test]
fn rule_702_56a_copies_for_each_payment() {
    let s = Scenario::new()
        .card_in_hand(P0, zap(true))
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = cast_zap(&s, 2).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    assert_eq!(s.stack.len(), 2, "the spell and its replicate trigger");
    let s = settle_all(&s);
    assert_eq!(s.player(P1).life, 17);
}

/// Rule 601.2f: each payment adds the cost.
#[test]
fn rule_702_56a_each_payment_costs() {
    let s = Scenario::new()
        .card_in_hand(P0, zap(true))
        .mana(P0, ManaType::Red, 2)
        .build();
    assert!(cast_zap(&s, 2).is_err());
    let s = Scenario::new()
        .card_in_hand(P0, zap(false))
        .mana(P0, ManaType::Red, 3)
        .build();
    assert!(cast_zap(&s, 1).is_err(), "no replicate to pay");
}

/// Ruling: the copies are made even if the spell is countered before the
/// replicate trigger resolves.
#[test]
fn rule_702_56a_copies_even_if_the_original_is_countered() {
    let counter = CardDefinition::instant(OracleId::new("test-counter"), "Negate", "{0}")
        .spell(vec![TargetSpec::spell()], Effect::counter(0));
    let s = Scenario::new()
        .card_in_hand(P0, zap(true))
        .card_in_hand(P0, counter)
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = cast_zap(&s, 1).unwrap();
    let spell = s
        .stack
        .iter()
        .map(|e| e.source_object())
        .find(|id| s.object(*id).is_some_and(|o| o.card.name == "Zap"))
        .unwrap();
    let negate = s.find_in_hand_named(P0, "Negate").unwrap();
    let s = cast_from(
        &s,
        P0,
        negate,
        vec![Target::Object(spell)],
        Payment::default(),
    )
    .unwrap();
    let s = settle_all(&s);
    assert_eq!(s.player(P1).life, 19, "the copy resolved");
}

/// Rules 702.56a-b: a granted replicate whose cost is the spell's mana
/// cost (Djinn Illuminatus), separate from a printed one.
#[test]
fn rule_702_56b_granted_replicate_is_a_separate_instance() {
    let djinn = CardDefinition::creature(
        OracleId::new("test-djinn"),
        "Djinn",
        "{0}",
        &["Djinn"],
        3,
        5,
    )
    .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
        spells: ObjectFilter::spell().any_type(&[CardType::Instant, CardType::Sorcery]),
        ability: Box::new(Ability::replicate_its_mana_cost()),
    }));
    let s = Scenario::new()
        .permanent(P0, djinn)
        .card_in_hand(P0, zap(true))
        .mana(P0, ManaType::Red, 3)
        .build();
    let info = mtg_engine::queries::cast_info(&s, s.find_in_hand_named(P0, "Zap").unwrap(), false)
        .unwrap();
    assert_eq!(info.replicate.len(), 2);
    let id = s.find_in_hand_named(P0, "Zap").unwrap();
    // {R} + {1} once (printed) + {R} once (granted).
    let mut p = Payment::from_pool();
    p.additional = vec![
        AdditionalCost::Replicate {
            instance: 0,
            times: 1,
        },
        AdditionalCost::Replicate {
            instance: 1,
            times: 1,
        },
    ];
    let s = cast_from(&s, P0, id, vec![Target::Player(P1)], p).unwrap();
    assert_eq!(s.stack.len(), 3, "two replicate triggers");
    let s = settle_all(&s);
    assert_eq!(s.player(P1).life, 17);
}

/// Resolves the stack, each copy keeping its target (rule 707.10c).
fn settle_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    for _ in 0..30 {
        if s.stack.is_empty() && s.pending.is_none() {
            break;
        }
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::NewTargets { .. },
                ..
            }) => choose_targets(&s, P0, vec![Target::Player(P1)]),
            _ => resolve_top(&s),
        };
    }
    s
}

/// Rules 702.56a / 107.14: "Replicate—Pay {E}{E}": each time it's paid costs
/// two energy counters, and the spell is copied that many times; not more
/// times than there's energy for (118.3).
#[test]
fn rule_702_56a_replicate_paid_with_energy() {
    let card = CardDefinition::sorcery(OracleId::new("test-zap"), "Zap", "{R}")
        .spell(vec![TargetSpec::any_target()], Effect::damage(1, 0))
        .with_ability(Ability::replicate_energy(2));
    let mut s = Scenario::new()
        .card_in_hand(P0, card)
        .mana(P0, ManaType::Red, 1)
        .build();
    s.player_mut(P0).set_energy(5);
    let id = s.find_in_hand_named(P0, "Zap").unwrap();
    let info = queries::cast_info(&s, id, false).unwrap();
    assert_eq!(info.replicate, vec!["{E}{E}"]);
    assert!(cast_zap(&s, 3).is_err(), "six energy");
    let unpaid = cast_zap(&s, 0).unwrap();
    assert_eq!((unpaid.player(P0).energy(), unpaid.stack.len()), (5, 1));
    let s = cast_zap(&s, 2).unwrap();
    assert_eq!(s.player(P0).energy(), 1);
    let s = settle_all(&s);
    assert_eq!(s.player(P1).life, 17);
}

/// Rule 702.56a with a cost that isn't mana (118.8): "Replicate—Tap an
/// untapped Horror you control": as many different untapped ones as it's
/// paid times, tapped as it's cast; the query asks what one payment needs.
#[test]
fn rule_702_56a_a_replicate_cost_that_isnt_mana() {
    let ritual = CardDefinition::instant(OracleId::new("test-ritual"), "Ritual", "{0}")
        .spell(vec![TargetSpec::any_target()], Effect::damage(1, 0))
        .with_ability(Ability::replicate_with(vec![Cost::tap_matching(
            ObjectFilter::permanent().subtype("Horror"),
            1,
        )]));
    let horror = || {
        CardDefinition::creature(
            OracleId::new("test-horror"),
            "Horror",
            "{0}",
            &["Horror"],
            1,
            1,
        )
    };
    let s = Scenario::new()
        .card_in_hand(P0, ritual)
        .permanent(P0, horror())
        .permanent(P0, horror())
        .permanent(P1, horror())
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let spell = s.find_in_hand_named(P0, "Ritual").unwrap();
    let on = |p| -> Vec<ObjectId> {
        let on = s.battlefield.iter().copied();
        on.filter(|id| {
            let o = s.object(*id).unwrap();
            o.controller == p && o.card.name == "Horror"
        })
        .collect()
    };
    let mine = on(P0);
    let theirs = on(P1);
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let info = mtg_engine::queries::cast_info(&s, spell, false).unwrap();
    assert_eq!(info.replicate_costs.len(), 1);
    assert_eq!(info.replicate_costs[0][0].candidates, mine);
    let words = info.labels.replicate.join(" ");
    assert!(words.contains("untapped Horror"), "{words}");
    let paid = |times, ids: &[ObjectId]| {
        let mut p = replicated(0, times);
        p.additional.push(AdditionalCost::Tap(ids.to_vec()));
        cast_from(&s, P0, spell, vec![Target::Player(P1)], p)
    };
    let twice = paid(2, &mine).unwrap();
    assert!(mine.iter().all(|id| twice.object(*id).unwrap().tapped));
    assert_eq!(settle_all(&twice).player(P1).life, 17);
    let once = paid(1, &mine[..1]).unwrap();
    assert_eq!(settle_all(&once).player(P1).life, 18);
    assert!(paid(2, &mine[..1]).is_err(), "two payments, two Horrors");
    assert!(paid(2, &[mine[0], mine[0]]).is_err(), "each only once");
    assert!(paid(1, &theirs[..1]).is_err());
    assert!(paid(1, &[cub]).is_err());
    let words = mtg_engine::queries::describe::describe_ability(
        s.object(spell).unwrap().card.abilities.last().unwrap(),
    );
    assert!(words.starts_with("Replicate—"), "{words}");
}
