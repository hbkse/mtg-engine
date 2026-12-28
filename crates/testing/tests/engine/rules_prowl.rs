//! Prowl (rule 702.76): an alternative cost available once a source you
//! controlled that had one of the spell's creature types dealt combat
//! damage to a player this turn.

use crate::common::*;
use mtg_engine::*;

fn creature(id: &str, name: &str, types: &[&str]) -> CardDefinition {
    CardDefinition::creature(OracleId::new(id), name, "{1}", types, 2, 2)
}

/// A Goblin Rogue costing {5} with "Prowl {R}".
fn sneak() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-sneak"),
        "Sneak",
        "{5}",
        &["Goblin", "Rogue"],
        1,
        1,
    )
    .with_ability(Ability::prowl("{R}"))
}

/// "Destroy target creature" for {0}.
fn doom() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-doom"), "Doom", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    )
}

fn prowled() -> Payment {
    let mut p = Payment::from_pool();
    p.alternative = Some(AlternativeCost::Printed);
    p
}

/// `attacker` attacks P1 unblocked; returns the state in the postcombat
/// main phase, with {R} in P0's pool.
fn after_combat(attacker: CardDefinition) -> GameState {
    let name = attacker.name.clone();
    let s = at_declare_attackers(
        &Scenario::new()
            .permanent(P0, attacker)
            .card_in_hand(P0, sneak())
            .card_in_hand(P0, doom())
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build(),
    );
    let a = s.find_on_battlefield_named(P0, &name).unwrap();
    let s = attack(&s, P0, &[a], P1);
    let mut s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 18);
    s.players[0].mana_pool.add(ManaType::Red, 1);
    s
}

fn cast_sneak(s: &GameState, p: Payment) -> Result<GameState, InvalidAction> {
    let id = s.find_in_hand_named(P0, "Sneak").unwrap();
    cast_from(s, P0, id, vec![], p)
}

/// Rule 702.76a: a Rogue you controlled dealt combat damage to a player
/// this turn: the prowl cost may be paid instead of the mana cost.
#[test]
fn rule_702_76a_prowl_after_a_shared_type_dealt_combat_damage() {
    let s = after_combat(creature("test-rogue", "Cutpurse", &["Human", "Rogue"]));
    let id = s.find_in_hand_named(P0, "Sneak").unwrap();
    let info = mtg_engine::queries::cast_info(&s, id, false).unwrap();
    assert!(info.alternative.is_some());
    let s = resolve_top(&cast_sneak(&s, prowled()).unwrap());
    assert!(s.find_on_battlefield_named(P0, "Sneak").is_some());
}

/// Rule 702.76a: damage by a creature sharing none of its creature types
/// doesn't allow it; nor does no combat damage at all.
#[test]
fn rule_702_76a_no_prowl_without_a_shared_creature_type() {
    let s = after_combat(creature("test-bear", "Bear", &["Bear"]));
    assert!(cast_sneak(&s, prowled()).is_err());
    let mut s = Scenario::new().card_in_hand(P0, sneak()).build();
    s.players[0].mana_pool.add(ManaType::Red, 1);
    assert!(cast_sneak(&s, prowled()).is_err());
}

/// Rule 702.73a: a changeling has every creature type, so its combat
/// damage enables any prowl cost.
#[test]
fn rule_702_76a_changeling_enables_prowl() {
    let shifter = creature("test-shifter", "Shifter", &["Shapeshifter"])
        .with_keywords(&[Keyword::Changeling]);
    let s = after_combat(shifter);
    assert!(cast_sneak(&s, prowled()).is_ok());
}

/// Rule 702.76a: the source is judged as it dealt the damage: a Rogue
/// that has died since still counts.
#[test]
fn rule_702_76a_source_judged_as_it_dealt_the_damage() {
    let s = after_combat(creature("test-rogue", "Cutpurse", &["Human", "Rogue"]));
    let rogue = s.find_on_battlefield_named(P0, "Cutpurse").unwrap();
    let doom = s.find_in_hand_named(P0, "Doom").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            doom,
            vec![Target::Object(rogue)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield_named(P0, "Cutpurse").is_none());
    assert!(cast_sneak(&s, prowled()).is_ok());
}

/// Rules 610.5 / 702.76a: "Dinosaur spells you cast have prowl {2}{R}": the
/// query for casting one offers the cost once a Dinosaur has dealt combat
/// damage to a player, and a changeling spell, which is every creature type
/// (702.73a), has it too.
#[test]
fn granted_prowl_is_offered() {
    let granter = CardDefinition::enchantment(OracleId::new("test-hunt"), "Test Hunt", "{0}")
        .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
            spells: ObjectFilter::spell().subtype("Dinosaur"),
            ability: Box::new(Ability::prowl("{2}{R}")),
        }));
    let spell = |name: &str, types: &[&str]| {
        CardDefinition::creature(OracleId::new(name), name, "{4}{G}", types, 3, 3)
    };
    let s = Scenario::new()
        .permanent(P0, granter)
        .permanent(P0, creature("test-rex", "Rex", &["Dinosaur"]))
        .card_in_hand(P0, spell("Raptor", &["Dinosaur"]))
        .card_in_hand(P0, spell("Ox", &["Ox"]))
        .card_in_hand(
            P0,
            spell("Shifter", &[]).with_keywords(&[Keyword::Changeling]),
        )
        .unknown_library(P1, 5)
        .build();
    let offers = |s: &GameState, name: &str| {
        let card = s.find_in_hand_named(P0, name).unwrap();
        let info = mtg_engine::queries::cast_info(s, card, false).unwrap();
        info.alternative
    };
    assert_eq!(offers(&s, "Raptor"), None, "no damage yet");
    let s = at_declare_attackers(&s);
    let rex = s.find_on_battlefield_named(P0, "Rex").unwrap();
    let s = attack(&s, P0, &[rex], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    for (name, offered) in [("Raptor", true), ("Ox", false), ("Shifter", true)] {
        assert_eq!(
            offers(&s, name).as_deref(),
            offered.then_some("{2}{R}"),
            "{name}"
        );
    }
}
