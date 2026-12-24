//! Soulbond (rule 702.95): two triggered abilities that pair a creature
//! with another unpaired creature you control as either enters, for as
//! long as both remain creatures on the battlefield under your control.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

/// "Test Bonder" {G} 1/1, soulbond; "As long as this creature is paired
/// with another creature, both creatures have flying."
fn bonder() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-bonder"),
        "Test Bonder",
        "{G}",
        &["Human"],
        1,
        1,
    )
    .soulbond()
    .with_ability(Ability::paired_creatures_have(Ability::Keyword(
        Keyword::Flying,
    )))
}

fn paired_with(s: &GameState, id: ObjectId) -> Option<ObjectId> {
    s.object(id).and_then(|o| o.paired).map(|p| p.with)
}

fn bonder_on_battlefield(s: &GameState) -> ObjectId {
    s.find_on_battlefield_named(P0, "Test Bonder").unwrap()
}

/// Casts the card named `name` from P0's hand and resolves the spell.
fn cast_and_resolve(s: &GameState, name: &str) -> GameState {
    let card = s.find_in_hand_named(P0, name).unwrap();
    resolve_top(&cast_from(s, P0, card, vec![], Payment::from_pool()).unwrap())
}

/// Rule 702.95a (first ability) / 702.95b: as the soulbond creature
/// enters, its controller may pair it with another unpaired creature they
/// control; both then have what the pair grants.
#[test]
fn rule_702_95a_pair_as_this_creature_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .card_in_hand(P0, bonder())
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = cast_and_resolve(&s, "Test Bonder");
    assert_eq!(s.stack.len(), 1, "soulbond triggered");
    let s = resolve_top(&s);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let me = bonder_on_battlefield(&s);
    assert!(
        s.pending.is_some(),
        "the controller chooses whether to pair"
    );
    let s = choose(&s, P0, vec![bears]);
    assert_eq!(paired_with(&s, me), Some(bears));
    assert_eq!(
        paired_with(&s, bears),
        Some(me),
        "702.95b: pairing is mutual"
    );
    assert!(s.has_keyword(me, Keyword::Flying));
    assert!(s.has_keyword(bears, Keyword::Flying));
}

/// Rule 702.95a: the pairing is optional ("you may").
#[test]
fn rule_702_95a_pairing_is_optional() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .card_in_hand(P0, bonder())
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_top(&cast_and_resolve(&s, "Test Bonder"));
    let s = choose(&s, P0, vec![]);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let me = bonder_on_battlefield(&s);
    assert_eq!(paired_with(&s, me), None);
    assert!(!s.has_keyword(me, Keyword::Flying));
    assert!(!s.has_keyword(bears, Keyword::Flying));
}

/// Rule 702.95a (first ability): with no other creature, it doesn't
/// trigger (the intervening "if", 603.4).
#[test]
fn rule_702_95a_no_other_creature_no_trigger() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .card_in_hand(P0, bonder())
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = cast_and_resolve(&s, "Test Bonder");
    assert!(s.stack.is_empty(), "an opponent's creature isn't yours");
}

/// Rule 702.95a (second ability): another creature entering under your
/// control may be paired with the unpaired soulbond creature.
#[test]
fn rule_702_95a_pair_as_another_creature_enters() {
    let s = Scenario::new()
        .permanent(P0, bonder())
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast_and_resolve(&s, "Grizzly Bears");
    assert_eq!(s.stack.len(), 1, "soulbond triggered");
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let me = bonder_on_battlefield(&s);
    assert_eq!(paired_with(&s, me), Some(bears));
    assert!(s.has_keyword(bears, Keyword::Flying));
}

/// Rule 702.95d / 603.4: a paired soulbond creature doesn't pair again
/// (its second ability's "both are unpaired" fails).
#[test]
fn rule_702_95d_a_creature_pairs_with_only_one() {
    let s = Scenario::new()
        .permanent(P0, bonder())
        .hand(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = option(&resolve_top(&cast_and_resolve(&s, "Grizzly Bears")), P0, 1);
    let me = bonder_on_battlefield(&s);
    let first = paired_with(&s, me).unwrap();
    let s = cast_and_resolve(&s, "Grizzly Bears");
    assert!(s.stack.is_empty(), "already paired: no trigger");
    assert_eq!(paired_with(&s, me), Some(first));
}

/// Rule 702.95c: a creature that left before the ability resolves isn't
/// paired, and neither is the soulbond creature.
#[test]
fn rule_702_95c_neither_paired_if_one_left() {
    let s = Scenario::new()
        .permanent(P0, bonder())
        .hand(P0, &[GRIZZLY_BEARS])
        .card_in_hand(
            P0,
            CardDefinition::instant(OracleId::new("test-slay"), "Slay", "{G}").spell(
                vec![TargetSpec::creature()],
                Effect::Destroy(Objects::Target(0)),
            ),
        )
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = cast_and_resolve(&s, "Grizzly Bears");
    assert_eq!(s.stack.len(), 1, "soulbond triggered");
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let slay = s.find_in_hand_named(P0, "Slay").unwrap();
    let s = cast_from(
        &s,
        P0,
        slay,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&resolve_top(&s));
    let me = bonder_on_battlefield(&s);
    assert_eq!(paired_with(&s, me), None);
    assert!(s.pending.is_none(), "they can't be paired: nothing to ask");
}

/// Rule 702.95e: the pair breaks when one of them leaves the battlefield;
/// the soulbond creature may then pair again.
#[test]
fn rule_702_95e_unpaired_when_partner_leaves() {
    let s = Scenario::new()
        .permanent(P0, bonder())
        .hand(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .card_in_hand(
            P0,
            CardDefinition::instant(OracleId::new("test-slay"), "Slay", "{G}").spell(
                vec![TargetSpec::creature()],
                Effect::Destroy(Objects::Target(0)),
            ),
        )
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = option(&resolve_top(&cast_and_resolve(&s, "Grizzly Bears")), P0, 1);
    let me = bonder_on_battlefield(&s);
    let bears = paired_with(&s, me).unwrap();
    let slay = s.find_in_hand_named(P0, "Slay").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            slay,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(paired_with(&s, me), None, "its partner died");
    assert!(!s.has_keyword(me, Keyword::Flying));
    let s = cast_and_resolve(&s, "Grizzly Bears");
    assert_eq!(s.stack.len(), 1, "unpaired again: soulbond triggers");
    let s = option(&resolve_top(&s), P0, 1);
    assert!(paired_with(&s, me).is_some());
}

/// Rule 702.95e: the pair breaks when another player gains control of
/// either creature, and doesn't come back when control returns.
#[test]
fn rule_702_95e_unpaired_on_control_change() {
    let steal = CardDefinition::instant(OracleId::new("test-steal"), "Steal", "{G}").spell(
        vec![TargetSpec::creature()],
        Effect::GainControl {
            what: Objects::Target(0),
            player: PlayerRef::Controller,
            until_end_of_turn: true,
        },
    );
    let s = Scenario::new()
        .permanent(P0, bonder())
        .hand(P0, &[GRIZZLY_BEARS])
        .card_in_hand(P1, steal)
        .mana(P0, ManaType::Green, 2)
        .mana(P1, ManaType::Green, 1)
        .build();
    let s = option(&resolve_top(&cast_and_resolve(&s, "Grizzly Bears")), P0, 1);
    let me = bonder_on_battlefield(&s);
    let bears = paired_with(&s, me).unwrap();
    // P0 passes priority to P1, who steals the Bears.
    let steal = s.find_in_hand_named(P1, "Steal").unwrap();
    let s = act(&s, GameAction::pass(P0));
    let s = cast_from(
        &s,
        P1,
        steal,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.object(bears).unwrap().controller, P1);
    assert_eq!(paired_with(&s, me), None);
    assert_eq!(paired_with(&s, bears), None);
    assert!(!s.has_keyword(me, Keyword::Flying));
    // Control returns at end of turn; they stay unpaired.
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(s.object(bears).unwrap().controller, P0);
    assert_eq!(paired_with(&s, me), None);
}

/// Rule 702.95a: "a creature with soulbond" (`KeywordAbility::Soulbond`).
#[test]
fn rule_702_95a_creature_with_soulbond() {
    let anthem =
        CardDefinition::enchantment(OracleId::new("test-bond-anthem"), "Bond Anthem", "{G}")
            .with_ability(Ability::anthem(
                ObjectFilter::creature().with_keyword_ability(KeywordAbility::Soulbond, true),
                1,
                1,
            ));
    let s = Scenario::new()
        .permanent(P0, bonder())
        .permanent(P0, anthem)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .build();
    let me = bonder_on_battlefield(&s);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(me), Some(2));
    assert_eq!(s.power(bears), Some(2), "unchanged");
}

/// Rules 707.9b / 702.95a: "a copy of this creature, except it has haste
/// and loses soulbond": neither of soulbond's triggered abilities is
/// copied, its other abilities are.
#[test]
fn rule_707_9b_a_copy_that_loses_soulbond() {
    let copier = CardDefinition::sorcery(OracleId::new("test-copier"), "Test Copier", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::CreateTokenCopies {
            of: Objects::Target(0),
            count: Amount::Fixed(1),
            extra: vec![],
            extra_subtypes: vec![],
            player: None,
            tapped: false,
            except: CopyExceptions {
                without_keyword_abilities: vec![KeywordAbility::Soulbond],
                add_abilities: vec![Ability::Keyword(Keyword::Haste)],
                ..Default::default()
            },
            attached_to: None,
        },
    );
    let s = Scenario::new()
        .permanent(P0, bonder())
        .card_in_hand(P0, copier)
        .build();
    let original = bonder_on_battlefield(&s);
    let card = s.find_in_hand_named(P0, "Test Copier").unwrap();
    let targets = vec![Target::Object(original)];
    let s = resolve_top(&cast_from(&s, P0, card, targets, Payment::default()).unwrap());
    let token = s
        .battlefield
        .iter()
        .copied()
        .find(|id| *id != original)
        .unwrap();
    let soulbond = |id| {
        s.ability_list(id)
            .iter()
            .filter(|a| KeywordAbility::Soulbond.is(a))
            .count()
    };
    assert_eq!((soulbond(original), soulbond(token)), (2, 0));
    assert!(s.has_keyword(token, Keyword::Haste));
    assert_eq!(s.ability_list(token).len(), 2, "haste and the pair's");
    assert_eq!(s.stack.len(), 1, "only the original's soulbond triggers");
}
