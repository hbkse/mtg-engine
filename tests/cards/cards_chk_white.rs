//! Behaviour tests for the white Champions of Kamigawa (CHK) cards: each test
//! puts the card in a position and checks it does what its oracle text says.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Takeno, Samurai General: each other Samurai you control gets +1/+1 for
/// each point of bushido it has: 2 for Battle-Mad Ronin, 1 for Sensei
/// Golden-Tail, the number of attacking creatures for Fumiko; not Takeno,
/// nor an opponent's Samurai.
#[test]
fn takeno_counts_points_of_bushido() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                TAKENO_SAMURAI_GENERAL,
                BATTLE_MAD_RONIN,
                SENSEI_GOLDEN_TAIL,
                FUMIKO_THE_LOWBLOOD,
            ],
        )
        .battlefield(P1, &[BATTLE_MAD_RONIN])
        .build();
    let pt = |s: &GameState, p, card: &OracleId| {
        let id = s.find_on_battlefield(p, card).unwrap();
        (s.power(id).unwrap(), s.toughness(id).unwrap())
    };
    assert_eq!(pt(&s, P0, &TAKENO_SAMURAI_GENERAL), (3, 3));
    assert_eq!(pt(&s, P0, &BATTLE_MAD_RONIN), (3, 3));
    assert_eq!(pt(&s, P0, &SENSEI_GOLDEN_TAIL), (3, 2));
    assert_eq!(pt(&s, P0, &FUMIKO_THE_LOWBLOOD), (3, 2));
    assert_eq!(pt(&s, P1, &BATTLE_MAD_RONIN), (1, 1));
    let s = to_declare_attackers(&s);
    let attackers = [
        s.find_on_battlefield(P0, &BATTLE_MAD_RONIN).unwrap(),
        s.find_on_battlefield(P0, &FUMIKO_THE_LOWBLOOD).unwrap(),
    ];
    let s = attack(&s, P0, &attackers, P1);
    assert_eq!(pt(&s, P0, &FUMIKO_THE_LOWBLOOD), (5, 4), "bushido X is 2");
}

/// Sensei Golden-Tail: the creature keeps bushido 1 and the Samurai type
/// after the turn; trained twice, each bushido triggers separately.
#[test]
fn sensei_golden_tail_trains_for_good() {
    let s = Scenario::new()
        .battlefield(P0, &[SENSEI_GOLDEN_TAIL, GRIZZLY_BEARS, PLAINS, PLAINS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let sensei = s.find_on_battlefield(P0, &SENSEI_GOLDEN_TAIL).unwrap();
    let plains: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Plains")
        .map(|o| o.id)
        .collect();
    let i = ability_index(&s, sensei, "training counter");
    let train = |s: &GameState| {
        let to = vec![Target::Object(bears)];
        resolve_top(&activate(s, P0, sensei, i, to, Payment::tap(&plains)).unwrap())
    };
    let s = train(&s);
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    let s = train(&s);
    let training = CounterKind::Named("training".into());
    assert_eq!(s.object(bears).unwrap().counter(&training), 2);
    let c = s.characteristics(bears).unwrap();
    assert!(c.has_subtype("Samurai") && c.has_subtype("Bear"));
    let s = to_declare_blockers(&attack(&to_declare_attackers(&s), P0, &[bears], P1));
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = block(&s, P1, lions, bears);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.power(bears), Some(4));
}

/// Kitsune Mystic: flips at any end step with two Auras on it, not with
/// one; Autumn-Tail then moves an Aura from creature to creature.
#[test]
fn kitsune_mystic_flips_with_two_auras() {
    let start = |auras: usize| {
        let mut s = Scenario::new()
            .battlefield(
                P0,
                &[KITSUNE_MYSTIC_AUTUMN_TAIL_KITSUNE_SAGE, GRIZZLY_BEARS],
            )
            .mana(P0, ManaType::White, 8)
            .hand(P0, &[HOLY_STRENGTH, HOLY_STRENGTH])
            .build();
        let id = s
            .find_on_battlefield(P0, &KITSUNE_MYSTIC_AUTUMN_TAIL_KITSUNE_SAGE)
            .unwrap();
        for _ in 0..auras {
            let on = vec![Target::Object(id)];
            s = resolve_top(&cast(&s, P0, &HOLY_STRENGTH, on, Payment::from_pool()));
        }
        (advance_until(&s, |s| s.turn.step == Step::End), id)
    };
    let (s, _) = start(1);
    assert!(s.stack.is_empty(), "an intervening if");
    let (s, id) = start(2);
    let s = resolve_top(&s);
    assert_eq!(face_name(&s, id), "Autumn-Tail, Kitsune Sage");
    assert_eq!(s.power(id), Some(6), "4/5 with two Holy Strengths");
    let s = {
        let mut s = s;
        s.players[0].mana_pool.add(ManaType::White, 1);
        s
    };
    let aura = s.find_on_battlefield(P0, &HOLY_STRENGTH).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let moved = activate(
        &s,
        P0,
        id,
        0,
        vec![Target::Object(aura)],
        Payment::from_pool(),
    );
    let s = resolve_top(&moved.unwrap());
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![bears])
    } else {
        s
    };
    assert_eq!(s.object(aura).unwrap().attached_to, Some(bears));
    assert_eq!((s.power(bears), s.power(id)), (Some(3), Some(5)));
}

fn on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card).unwrap()
}

fn go(s: &GameState, p: PlayerId, card: &OracleId, targets: Vec<Target>) -> GameState {
    cast(s, p, card, targets, Payment::from_pool())
}

/// Samurai of the Pale Curtain: a permanent is exiled instead of put into a
/// graveyard; a card from elsewhere isn't.
#[test]
fn samurai_of_the_pale_curtain_exiles_permanents_only() {
    let s = Scenario::new()
        .battlefield(P0, &[SAMURAI_OF_THE_PALE_CURTAIN])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = on(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&go(&s, P0, &MURDER, vec![Target::Object(bears)]));
    assert!(s.player(P1).graveyard.is_empty());
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
    assert_eq!(s.player(P0).graveyard.len(), 1, "Murder itself");
}
