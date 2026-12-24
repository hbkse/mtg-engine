//! Behaviour tests for the colorless Zendikar Rising (ZNR) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Stonework Packbeast: "Stonework Packbeast is also a Cleric, Rogue,
/// Warrior, and Wizard." (rule 604.3: in every zone) "{2}: Add one mana of
/// any color."
#[test]
fn stonework_packbeast_is_also_every_party_type() {
    let s = Scenario::new()
        .battlefield(P0, &[STONEWORK_PACKBEAST])
        .hand(P0, &[STONEWORK_PACKBEAST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let on_bf = s.find_on_battlefield(P0, &STONEWORK_PACKBEAST).unwrap();
    let in_hand = s.find_in_hand(P0, &STONEWORK_PACKBEAST).unwrap();
    for id in [on_bf, in_hand] {
        let c = s.characteristics(id).unwrap();
        for t in ["Beast", "Cleric", "Rogue", "Warrior", "Wizard"] {
            assert!(c.has_subtype(t), "{t}");
        }
    }
    assert_eq!(s.mana_choices(on_bf, 1).len(), 5);
}

/// Relic Amulet: "Whenever you cast an instant, sorcery, or Wizard spell,
/// put a charge counter on this artifact."
#[test]
fn relic_amulet_charges_on_instants_and_wizards() {
    let charge = CounterKind::Named("charge".into());
    let s = Scenario::new()
        .battlefield(P0, &[RELIC_AMULET])
        .hand(P0, &[SHOCK, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let amulet = s.find_on_battlefield(P0, &RELIC_AMULET).unwrap();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.object(amulet).unwrap().counter(&charge), 1);
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(s.object(amulet).unwrap().counter(&charge), 1, "a Bear");
}

/// Relic Amulet: "{2}, {T}, Remove all charge counters from this artifact:
/// It deals that much damage to target creature." (rule 107.3c: X is the
/// number of counters as it's activated)
#[test]
fn relic_amulet_deals_damage_equal_to_the_counters_removed() {
    let charge = CounterKind::Named("charge".into());
    let s = Scenario::new()
        .battlefield(P0, &[RELIC_AMULET])
        .counters(P0, &RELIC_AMULET, charge.clone(), 3)
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let amulet = s.find_on_battlefield(P0, &RELIC_AMULET).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let i = ability_index(&s, amulet, "Remove all charge counters");
    let s = activate(
        &s,
        P0,
        amulet,
        i,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    )
    .unwrap();
    assert_eq!(s.object(amulet).unwrap().counter(&charge), 0);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none(), "3 damage");
}

// ----- Colorless artifacts, creatures and lands (kicker, Equipment, party) --------------------

fn kicked_pool() -> Payment {
    Payment {
        additional: vec![AdditionalCost::Kicker { times: 1 }],
        ..Payment::from_pool()
    }
}

fn try_attack(s: &GameState, attacker: ObjectId) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker,
                target: AttackTarget::Player(P1),
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    )
}

/// Casts an Equipment from the pool and resolves the spell and its "attach
/// it to target creature you control" trigger.
fn cast_equipment(s: &GameState, card: &OracleId, creature: ObjectId) -> GameState {
    let s = resolve_top(&cast(s, P0, card, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Object(creature)]);
    resolve_top(&s)
}

/// Cliffhaven Kitesail: attaches itself on entering; equipped creature has flying.
#[test]
fn cliffhaven_kitesail_attaches_and_grants_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[CLIFFHAVEN_KITESAIL])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(!s.has_keyword(bears, Keyword::Flying));
    let s = cast_equipment(&s, &CLIFFHAVEN_KITESAIL, bears);
    assert!(s.has_keyword(bears, Keyword::Flying));
}

/// Utility Knife: +1/+1 to the equipped creature, attached on entering.
#[test]
fn utility_knife_attaches_and_gives_plus_one() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[UTILITY_KNIFE])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_equipment(&s, &UTILITY_KNIFE, bears);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
}

/// Relic Axe: +1/+1, but +2/+1 instead for a Warrior.
#[test]
fn relic_axe_gives_a_warrior_plus_two_plus_one() {
    for creature in [GRIZZLY_BEARS, KARGAN_WARLEADER] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&creature))
            .hand(P0, &[RELIC_AXE])
            .mana(P0, ManaType::Colorless, 2)
            .build();
        let c = s.find_on_battlefield(P0, &creature).unwrap();
        let base = (s.power(c).unwrap(), s.toughness(c).unwrap());
        let s = cast_equipment(&s, &RELIC_AXE, c);
        let got = (s.power(c).unwrap(), s.toughness(c).unwrap());
        if creature == GRIZZLY_BEARS {
            assert_eq!(got, (base.0 + 1, base.1 + 1));
        } else {
            assert_eq!(got, (base.0 + 2, base.1 + 1));
        }
    }
}

/// Ravager's Mace: +1/+0 for each creature in your party, and menace.
#[test]
fn ravagers_mace_counts_the_party_and_grants_menace() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, KARGAN_WARLEADER])
        .hand(P0, &[RAVAGERS_MACE])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_equipment(&s, &RAVAGERS_MACE, bears);
    // The party: the Warrior (Kargan Warleader) alone; Bears is no party type.
    assert_eq!(s.power(bears), Some(3));
    assert!(s.has_keyword(bears, Keyword::Menace));
}

/// Sea Gate Colossus: costs {1} less for each creature in your party.
#[test]
fn sea_gate_colossus_costs_less_per_party_member() {
    let s = Scenario::new()
        .battlefield(P0, &[KARGAN_WARLEADER])
        .hand(P0, &[SEA_GATE_COLOSSUS])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    assert!(try_cast(&s, P0, &SEA_GATE_COLOSSUS, vec![], Payment::from_pool()).is_err());
    let s = Scenario::new()
        .battlefield(P0, &[KARGAN_WARLEADER, STONEWORK_PACKBEAST])
        .hand(P0, &[SEA_GATE_COLOSSUS])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    // The Packbeast is a Cleric, Rogue, Warrior and Wizard at once, but a
    // creature fills one slot: two party members, so {5} does.
    assert!(try_cast(&s, P0, &SEA_GATE_COLOSSUS, vec![], Payment::from_pool()).is_ok());
}

/// Forsaken Monument: colorless creatures you control get +2/+2.
#[test]
fn forsaken_monument_pumps_only_colorless_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[FORSAKEN_MONUMENT, STONEWORK_PACKBEAST, GRIZZLY_BEARS])
        .battlefield(P1, &[STONEWORK_PACKBEAST])
        .build();
    let mine = s.find_on_battlefield(P0, &STONEWORK_PACKBEAST).unwrap();
    let theirs = s.find_on_battlefield(P1, &STONEWORK_PACKBEAST).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(mine), Some(s.power(theirs).unwrap() + 2));
    assert_eq!(s.power(bears), Some(2), "green");
}

/// Forsaken Monument: casting a colorless spell gains 2 life; a colored one doesn't.
#[test]
fn forsaken_monument_gains_life_for_colorless_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[FORSAKEN_MONUMENT])
        .hand(P0, &[SPARE_SUPPLIES, GRIZZLY_BEARS])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let life = s.player(P0).life;
    let s = cast(&s, P0, &SPARE_SUPPLIES, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, life + 2);
    let s = resolve_top(&resolve_top(&s));
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, life + 2, "a green spell");
}

/// Forsaken Monument: tapping a permanent for {C} adds an additional {C}.
#[test]
fn forsaken_monument_doubles_colorless_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[FORSAKEN_MONUMENT, THRONE_OF_MAKINDI, FOREST])
        .build();
    let throne = s.find_on_battlefield(P0, &THRONE_OF_MAKINDI).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let t = activate(&s, P0, throne, 0, vec![], Payment::default()).unwrap();
    assert_eq!(t.player(P0).mana_pool.get(ManaType::Colorless), 2);
    let f = activate(&s, P0, forest, 0, vec![], Payment::default()).unwrap();
    assert_eq!(f.player(P0).mana_pool.get(ManaType::Colorless), 0);
    assert_eq!(f.player(P0).mana_pool.get(ManaType::Green), 1);
}

/// Myriad Construct: kicked, it enters with a counter per nonbasic land opponents control.
#[test]
fn myriad_construct_kicked_counts_opposing_nonbasic_lands() {
    let build = || {
        Scenario::new()
            .hand(P0, &[MYRIAD_CONSTRUCT])
            .battlefield(P1, &[BASE_CAMP, THRONE_OF_MAKINDI, FOREST])
            .battlefield(P0, &[BASE_CAMP])
            .mana(P0, ManaType::Colorless, 7)
            .build()
    };
    let s = build();
    let s = resolve_top(&cast(&s, P0, &MYRIAD_CONSTRUCT, vec![], kicked_pool()));
    let c = s.find_on_battlefield(P0, &MYRIAD_CONSTRUCT).unwrap();
    assert_eq!(s.power(c), Some(6), "two nonbasic lands of the opponent");
    let s = build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MYRIAD_CONSTRUCT,
        vec![],
        Payment::from_pool(),
    ));
    let c = s.find_on_battlefield(P0, &MYRIAD_CONSTRUCT).unwrap();
    assert_eq!(s.power(c), Some(4), "not kicked");
}

/// Myriad Construct: becoming the target of a spell sacrifices it for tokens equal to its power.
#[test]
fn myriad_construct_trades_itself_for_tokens_when_targeted() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[MYRIAD_CONSTRUCT])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let c = s.find_on_battlefield(P0, &MYRIAD_CONSTRUCT).unwrap();
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(c)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &MYRIAD_CONSTRUCT).is_none());
    let tokens = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Construct Token")
        .count();
    assert_eq!(tokens, 4);
}

/// Relic Golem: can't attack unless an opponent has eight or more cards in their graveyard.
#[test]
fn relic_golem_attacks_only_against_a_full_graveyard() {
    let build = |n: usize| {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[RELIC_GOLEM])
            .graveyard(P1, &vec![FOREST; n])
            .build()
    };
    let s = build(7);
    let g = s.find_on_battlefield(P0, &RELIC_GOLEM).unwrap();
    assert!(try_attack(&s, g).is_err());
    let s = build(8);
    let g = s.find_on_battlefield(P0, &RELIC_GOLEM).unwrap();
    assert!(try_attack(&s, g).is_ok());
}

/// Relic Golem: "{2}, {T}: Target player mills two cards."
#[test]
fn relic_golem_mills_two() {
    let s = Scenario::new()
        .battlefield(P0, &[RELIC_GOLEM])
        .library(P1, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let g = s.find_on_battlefield(P0, &RELIC_GOLEM).unwrap();
    let i = ability_index(&s, g, "mills two");
    let s = activate(&s, P0, g, i, vec![Target::Player(P1)], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).graveyard.len(), 2);
}

/// Relic Vial: sacrifice a creature to draw; with a Cleric it drains on creature deaths.
#[test]
fn relic_vial_draws_for_a_sacrificed_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[RELIC_VIAL, GRIZZLY_BEARS])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let v = s.find_on_battlefield(P0, &RELIC_VIAL).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, v, "Draw a card");
    let hand = s.player(P0).hand.len();
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(bears)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, v, i, vec![], pay).unwrap());
    assert_eq!(s.player(P0).hand.len(), hand + 1);
}

#[test]
fn relic_vial_drains_only_while_you_control_a_cleric() {
    for (with_cleric, drained) in [(true, true), (false, false)] {
        let mut b = Scenario::new()
            .battlefield(P0, &[RELIC_VIAL, GRIZZLY_BEARS])
            .library(P0, &[FOREST, FOREST])
            .mana(P0, ManaType::Colorless, 2);
        if with_cleric {
            b = b.battlefield(P0, &[STONEWORK_PACKBEAST]);
        }
        let s = b.build();
        let v = s.find_on_battlefield(P0, &RELIC_VIAL).unwrap();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let i = ability_index(&s, v, "Draw a card");
        let pay = Payment {
            additional: vec![AdditionalCost::Sacrifice(bears)],
            ..Payment::from_pool()
        };
        let s = resolve_top(&activate(&s, P0, v, i, vec![], pay).unwrap());
        let s = if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        };
        assert_eq!(s.player(P1).life == 19, drained, "cleric: {with_cleric}");
    }
}

/// Ruling (rule 603.10a): "If you sacrifice the only Cleric you control to
/// activate Relic Vial's first ability, the triggered ability it gives
/// itself triggers": it looks back at the Vial as it was before.
#[test]
fn relic_vial_drains_for_the_only_cleric_sacrificed_to_it() {
    let s = Scenario::new()
        .battlefield(P0, &[RELIC_VIAL, STONEWORK_PACKBEAST])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let v = s.find_on_battlefield(P0, &RELIC_VIAL).unwrap();
    let cleric = s.find_on_battlefield(P0, &STONEWORK_PACKBEAST).unwrap();
    let i = ability_index(&s, v, "Draw a card");
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(cleric)],
        ..Payment::from_pool()
    };
    let mut s = activate(&s, P0, v, i, vec![], pay).unwrap();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    assert_eq!(s.player(P1).life, 19, "drained");
    assert_eq!(s.player(P0).life, 21);
}

/// Skyclave Relic: kicked, it makes two tapped copies of itself; unkicked, none.
#[test]
fn skyclave_relic_kicked_makes_two_tapped_copies() {
    let s = Scenario::new()
        .hand(P0, &[SKYCLAVE_RELIC])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let s = resolve_top(&cast(&s, P0, &SKYCLAVE_RELIC, vec![], kicked_pool()));
    let s = resolve_top(&s);
    let relics: Vec<_> = s
        .permanents()
        .filter(|o| o.card.name == "Skyclave Relic")
        .collect();
    assert_eq!(relics.len(), 3);
    assert_eq!(relics.iter().filter(|o| o.tapped).count(), 2);
    let s = Scenario::new()
        .hand(P0, &[SKYCLAVE_RELIC])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &SKYCLAVE_RELIC, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty());
    assert_eq!(
        s.permanents()
            .filter(|o| o.card.name == "Skyclave Relic")
            .count(),
        1
    );
}

/// Skyclave Sentinel: with a +1/+1 counter it may attack; otherwise defender stands.
#[test]
fn skyclave_sentinel_attacks_only_with_a_counter() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SKYCLAVE_SENTINEL])
        .build();
    let sen = s.find_on_battlefield(P0, &SKYCLAVE_SENTINEL).unwrap();
    assert!(try_attack(&s, sen).is_err());
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SKYCLAVE_SENTINEL])
        .counters(P0, &SKYCLAVE_SENTINEL, CounterKind::PlusOnePlusOne, 1)
        .build();
    let sen = s.find_on_battlefield(P0, &SKYCLAVE_SENTINEL).unwrap();
    assert!(try_attack(&s, sen).is_ok());
}

#[test]
fn skyclave_sentinel_kicked_enters_with_two_counters() {
    let s = Scenario::new()
        .hand(P0, &[SKYCLAVE_SENTINEL])
        .mana(P0, ManaType::Colorless, 7)
        .build();
    let s = resolve_top(&cast(&s, P0, &SKYCLAVE_SENTINEL, vec![], kicked_pool()));
    let sen = s.find_on_battlefield(P0, &SKYCLAVE_SENTINEL).unwrap();
    assert_eq!(s.power(sen), Some(4));
}

/// Spare Supplies: enters tapped, draws on entering, and can be cashed in.
#[test]
fn spare_supplies_draws_twice_over_its_life() {
    let s = Scenario::new()
        .hand(P0, &[SPARE_SUPPLIES])
        .library(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SPARE_SUPPLIES,
        vec![],
        Payment::from_pool(),
    )));
    let ss = s.find_on_battlefield(P0, &SPARE_SUPPLIES).unwrap();
    assert!(s.object(ss).unwrap().tapped);
    assert_eq!(s.player(P0).hand.len(), 1);
    let s = Scenario::new()
        .battlefield(P0, &[SPARE_SUPPLIES])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let ss = s.find_on_battlefield(P0, &SPARE_SUPPLIES).unwrap();
    let i = ability_index(&s, ss, "Sacrifice this artifact");
    let s = resolve_top(&activate(&s, P0, ss, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_on_battlefield(P0, &SPARE_SUPPLIES).is_none());
}

/// Base Camp: enters tapped.
#[test]
fn base_camp_enters_tapped() {
    let s = Scenario::new().hand(P0, &[BASE_CAMP]).build();
    let s = play_land(&s, P0, &BASE_CAMP);
    let bc = s.find_on_battlefield(P0, &BASE_CAMP).unwrap();
    assert!(s.object(bc).unwrap().tapped);
}

/// Base Camp: {C}, or any color restricted to party-type spells.
#[test]
fn base_camp_colored_mana_pays_for_party_spells_only() {
    let s = Scenario::new()
        .battlefield(P0, &[BASE_CAMP, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[KARGAN_WARLEADER, GRIZZLY_BEARS])
        .build();
    let bc = s.find_on_battlefield(P0, &BASE_CAMP).unwrap();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    // {1}{R}{W}: the white comes from Base Camp, for a Warrior spell.
    assert_eq!(s.mana_choices(bc, 2).len(), 5);
    let camp = |m| ManaSource::new(bc, 2, Some(m));
    let mut pay = Payment::tap(&[mountains[0], mountains[1]]);
    pay.mana_sources.push(camp(ManaType::White));
    assert!(try_cast(&s, P0, &KARGAN_WARLEADER, vec![], pay).is_ok());
    // {1}{G}: the green would have to come from Base Camp, for a Bear.
    let mut pay = Payment::tap(&[mountains[0]]);
    pay.mana_sources.push(camp(ManaType::Green));
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], pay).is_err());
}

/// Throne of Makindi: {1}, {T}: a charge counter.
#[test]
fn throne_of_makindi_stores_a_charge() {
    let charge = CounterKind::Named("charge".into());
    let s = Scenario::new()
        .battlefield(P0, &[THRONE_OF_MAKINDI])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let t = s.find_on_battlefield(P0, &THRONE_OF_MAKINDI).unwrap();
    let i = ability_index(&s, t, "Put a charge counter");
    let s = resolve_top(&activate(&s, P0, t, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.object(t).unwrap().counter(&charge), 1);
}

/// Throne of Makindi: the charge counter buys two mana of one color, for kicked spells only.
#[test]
fn throne_of_makindi_mana_pays_only_for_kicked_spells() {
    let charge = CounterKind::Named("charge".into());
    let s = Scenario::new()
        .battlefield(P0, &[THRONE_OF_MAKINDI, FOREST, FOREST, FOREST, FOREST])
        .counters(P0, &THRONE_OF_MAKINDI, charge, 1)
        .hand(P0, &[SKYCLAVE_RELIC, GRIZZLY_BEARS])
        .build();
    let throne = s.find_on_battlefield(P0, &THRONE_OF_MAKINDI).unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let throne_mana = ManaSource::new(throne, 2, Some(ManaType::Green));
    // Skyclave Relic kicked costs {6}: four Forests and the Throne's two.
    let mut pay = Payment::tap(&forests);
    pay.mana_sources.push(throne_mana.clone());
    pay.additional = vec![AdditionalCost::Kicker { times: 1 }];
    assert!(try_cast(&s, P0, &SKYCLAVE_RELIC, vec![], pay).is_ok());
    // Unkicked, the Throne's mana can't be spent on Grizzly Bears {1}{G}.
    let mut pay = Payment::default();
    pay.mana_sources.push(throne_mana);
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], pay).is_err());
}
