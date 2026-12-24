//! Modular (rule 702.43): enters with N +1/+1 counters; when it dies, its
//! +1/+1 counters may go on target artifact creature.

use crate::common::*;
use mtg_engine::*;

fn construct(name: &str, modular: u32) -> CardDefinition {
    let c = CardDefinition::creature(OracleId::new(name), name, "{0}", &["Construct"], 0, 0)
        .also_type(CardType::Artifact);
    if modular > 0 {
        c.modular(modular)
    } else {
        c.with_pt(2, 2)
    }
}

fn murder() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("murder"), "murder", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    )
}

fn cast_named(s: &GameState, name: &str, targets: Vec<Target>) -> GameState {
    let card = s.find_in_hand_named(P0, name).unwrap();
    resolve_top(&cast_from(s, P0, card, targets, Payment::default()).unwrap())
}

fn named(s: &GameState, name: &str) -> ObjectId {
    s.find_on_battlefield(P0, &OracleId::new(name)).unwrap()
}

/// Rule 702.43a: both abilities, the counters counted as it last existed
/// (608.2h), those added since included; "you may".
#[test]
fn rule_702_43a_modular_moves_its_counters() {
    let s = Scenario::new()
        .card_in_hand(P0, construct("mod", 2))
        .card_in_hand(P0, murder())
        .permanent(P0, construct("plain", 0))
        .build();
    let s = cast_named(&s, "mod", vec![]);
    let id = named(&s, "mod");
    assert_eq!(s.power(id), Some(2));
    let mut s = s;
    *s.objects
        .get_mut(&id)
        .unwrap()
        .counters
        .get_mut(&CounterKind::PlusOnePlusOne)
        .unwrap() += 1;
    let s = cast_named(&s, "murder", vec![Target::Object(id)]);
    let plain = named(&s, "plain");
    let s = match &s.pending {
        Some(Decision::TriggerTargets { .. }) => {
            choose_targets(&s, P0, vec![Target::Object(plain)])
        }
        _ => s,
    };
    let s = resolve_top(&s);
    assert_eq!(option(&s, P0, 1).power(plain), Some(5));
    assert_eq!(option(&s, P0, 0).power(plain), Some(2));
}

/// "Creature with modular", whatever its N.
#[test]
fn modular_is_a_keyword_a_filter_can_ask_for() {
    let s = Scenario::new()
        .permanent(P0, construct("mod", 6))
        .permanent(P0, construct("plain", 0))
        .build();
    let modular = |id| {
        s.characteristics(id)
            .unwrap()
            .abilities
            .iter()
            .any(|a| KeywordAbility::Modular.is(a))
    };
    assert!(modular(named(&s, "mod")));
    assert!(!modular(named(&s, "plain")));
}

/// Rule 702.44c: a permanent entering as a copy of one with
/// modular—sunburst counts the colors of mana spent to cast itself.
#[test]
fn a_copy_with_modular_sunburst_counts_the_mana_spent_on_itself() {
    let original = CardDefinition::creature(OracleId::new("sun"), "sun", "{0}", &["Golem"], 0, 2)
        .also_type(CardType::Artifact)
        .modular_sunburst();
    let clone = OracleId::new("test-clone");
    let copier = CardDefinition::creature(clone.clone(), "clone", "{2}", &["Shapeshifter"], 0, 0)
        .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
            of: ObjectFilter::creature(),
            except: CopyExceptions::default(),
            then: None,
        }));
    let s = Scenario::new()
        .permanent(P0, original)
        .card_in_hand(P0, copier)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let sun = named(&s, "sun");
    let s = resolve_top(&cast(&s, P0, &clone, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![sun]);
    let copy = s.battlefield.iter().copied().find(|id| *id != sun).unwrap();
    assert_eq!(s.power(copy), Some(2));
}

/// Rules 614.1a / 702.43a: "if a modular triggered ability would put one or
/// more +1/+1 counters on a creature you control, that many plus one are put
/// on it instead": modular's own counters (a granted instance's too), not
/// those of anything else, and not the ones a creature enters with.
#[test]
fn a_replacement_for_what_a_modular_triggered_ability_puts() {
    let zabaz = |name: &str| {
        CardDefinition::enchantment(OracleId::new(name), name, "{0}").with_ability(Ability::Static(
            StaticAbility::Conditional {
                condition: Condition::ResolvingTriggeredAbilityOf(KeywordAbility::Modular),
                ability: Box::new(StaticAbility::Replace {
                    event: ProposedEvent::counters_put(
                        ObjectFilter::creature().you_control(),
                        Some(CounterKind::PlusOnePlusOne),
                        Who::Any,
                    ),
                    instead: Instead::Plus(Amount::Fixed(1)),
                }),
            },
        ))
    };
    let grow = CardDefinition::sorcery(OracleId::new("grow"), "grow", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::PutCounters {
            on: Objects::Target(0),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
        },
    );
    for (owner, bonus) in [(P0, 1), (P1, 0)] {
        let s = Scenario::new()
            .permanent(owner, zabaz("zabaz"))
            .card_in_hand(P0, construct("mod", 2))
            .card_in_hand(P0, murder())
            .card_in_hand(P0, grow.clone())
            .permanent(P0, construct("plain", 0))
            .build();
        let s = cast_named(&s, "mod", vec![]);
        let (id, plain) = (named(&s, "mod"), named(&s, "plain"));
        assert_eq!(s.power(id), Some(2), "entering isn't the triggered ability");
        let s = cast_named(&s, "grow", vec![Target::Object(plain)]);
        assert_eq!(s.power(plain), Some(3), "nor is another effect");
        let s = cast_named(&s, "murder", vec![Target::Object(id)]);
        let s = match &s.pending {
            Some(Decision::TriggerTargets { .. }) => {
                choose_targets(&s, P0, vec![Target::Object(plain)])
            }
            _ => s,
        };
        let s = option(&resolve_top(&s), P0, 1);
        assert_eq!(s.power(plain), Some(5 + bonus));
    }
}
