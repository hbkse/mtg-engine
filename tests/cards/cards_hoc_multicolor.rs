//! Behaviour tests for the multicolor cards of the Hobbit Eternal set
//! (HOC): each test casts, activates, triggers or attacks with the card and
//! checks the result against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// How many permanents with this subtype the player controls.
fn count_type(s: &GameState, p: PlayerId, subtype: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p)
        .filter(|o| s.characteristics(o.id).unwrap().has_subtype(subtype))
        .count()
}

/// Resolves the stack until it's empty or something is asked.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Gandalf, Party Guest's trigger resolving at the beginning of combat, with
/// `hand` in hand and `others` on the battlefield too.
fn gandalf_at_combat(hand: &[OracleId], others: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, others)
        .battlefield(P0, &[GANDALF_PARTY_GUEST])
        .hand(P0, hand)
        .unknown_library(P0, 5)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && s.priority.is_some()
    });
    assert_eq!(s.stack.len(), 1);
    resolve_top(&s)
}

/// Gandalf, Party Guest: X is twice the number of legendary Wizards you
/// control: himself alone, 2.
#[test]
fn gandalf_party_guest_casts_an_instant_or_sorcery_free() {
    let s = gandalf_at_combat(&[SHOCK, DIVINATION, GRIZZLY_BEARS], &[]);
    let id = |c: &OracleId| s.find_in_hand(P0, c).unwrap();
    assert!(
        cast_from(&s, P0, id(&DIVINATION), vec![], free()).is_err(),
        "mana value 3"
    );
    assert!(
        cast_from(&s, P0, id(&GRIZZLY_BEARS), vec![], free()).is_err(),
        "a creature"
    );
    let shocked = settle(&cast_from(&s, P0, id(&SHOCK), vec![Target::Player(P1)], free()).unwrap());
    assert_eq!(shocked.player(P1).life, 18);
    assert_eq!(shocked.player(P0).hand.len(), 2);
}

/// He may decline, and can't cast it later in the turn.
#[test]
fn gandalf_party_guest_may_decline() {
    let s = gandalf_at_combat(&[SHOCK], &[]);
    let s = option(&s, P0, 0);
    assert!(s.pending.is_none());
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    assert!(cast_from(&s, P0, shock, vec![Target::Player(P1)], free()).is_err());
}

/// The spell is judged, not the card: an Adventure that's an instant may be
/// cast, the creature may not (716.3).
#[test]
fn gandalf_party_guest_judges_the_spell_as_cast() {
    let s = gandalf_at_combat(&[RIMROCK_KNIGHT_BOULDER_RUSH], &[]);
    let card = s.find_in_hand(P0, &RIMROCK_KNIGHT_BOULDER_RUSH).unwrap();
    assert!(cast_from(&s, P0, card, vec![], free()).is_err());
    let gandalf = bf(&s, P0, &GANDALF_PARTY_GUEST);
    let s = cast_adventure(&s, P0, card, vec![Target::Object(gandalf)], free()).unwrap();
    assert_eq!(settle(&s).power(gandalf), Some(5));
}

/// Two legendary Wizards: mana value 4 or less.
#[test]
fn gandalf_party_guest_counts_legendary_wizards() {
    let s = gandalf_at_combat(
        &[INSPIRATION, TIDINGS],
        &[GANDALF_SHADOWS_FOE, PRODIGAL_SORCERER],
    );
    let id = |c: &OracleId| s.find_in_hand(P0, c).unwrap();
    assert!(cast_from(&s, P0, id(&TIDINGS), vec![], free()).is_err());
    cast_from(&s, P0, id(&INSPIRATION), vec![Target::Player(P0)], free()).unwrap();
}

/// Thorin, King of Durin's Folk: a Treasure for himself and for another
/// Dwarf, and other Dwarves get +1/+0 for each artifact token you control.
#[test]
fn thorin_king_of_durins_folk_makes_treasures_that_arm_dwarves() {
    let s = Scenario::new()
        .hand(
            P0,
            &[THORIN_KING_OF_DURINS_FOLK, DWARVEN_WARRIORS, GRIZZLY_BEARS],
        )
        .battlefield(P0, &[SOL_RING, DWARVEN_MINER])
        .battlefield(P1, &[DWARVEN_MINER])
        .mana(P0, ManaType::Red, 4)
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Green, 2)
        .build();
    let miner = bf(&s, P0, &DWARVEN_MINER);
    let base = s.power(miner).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &THORIN_KING_OF_DURINS_FOLK,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(count_type(&s, P0, "Treasure"), 1);
    assert_eq!(s.power(miner), Some(base + 1), "Sol Ring isn't a token");
    assert_eq!(s.power(bf(&s, P0, &THORIN_KING_OF_DURINS_FOLK)), Some(4));
    assert_eq!(s.power(bf(&s, P1, &DWARVEN_MINER)), Some(base));
    let mut s = s;
    s.players[0].mana_pool.add(ManaType::Red, 5);
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(count_type(&s, P0, "Treasure"), 1, "not a Dwarf");
    let s = settle(&cast(
        &s,
        P0,
        &DWARVEN_WARRIORS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(count_type(&s, P0, "Treasure"), 2);
    assert_eq!(s.power(miner), Some(base + 2));
}

/// Smaug the Impenetrable: that many Treasures for noncombat damage, none
/// for combat damage.
#[test]
fn smaug_the_impenetrable_makes_treasures_of_noncombat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[SMAUG_THE_IMPENETRABLE])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let smaug = bf(&s, P0, &SMAUG_THE_IMPENETRABLE);
    let bolted = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(smaug)],
        Payment::from_pool(),
    ));
    assert_eq!(count_type(&bolted, P0, "Treasure"), 3);
    let s = attack(&at_declare_attackers(&s), P0, &[smaug], P1);
    let s = to_declare_blockers(&s);
    let s = block(&s, P1, bf(&s, P1, &SERRA_ANGEL), smaug);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.object(smaug).unwrap().damage, 4);
    assert!(s.stack.is_empty());
}

/// Bard, Heir of Girion: others get +1/+1; one card however many attack.
#[test]
fn bard_heir_of_girion_draws_once_an_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[BARD_HEIR_OF_GIRION, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .build();
    let (bard, bears) = (bf(&s, P0, &BARD_HEIR_OF_GIRION), bf(&s, P0, &GRIZZLY_BEARS));
    assert_eq!((pt(&s, bard), pt(&s, bears)), ((4, 4), (3, 3)));
    assert_eq!(pt(&s, bf(&s, P1, &GRIZZLY_BEARS)), (2, 2));
    let s = settle(&attack(&at_declare_attackers(&s), P0, &[bard, bears], P1));
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Bolg, Erebor's Reckoning: at each combat, the opponent's too, other
/// Goblins and Orcs get +2/+2 and opposing creatures -1/-1.
#[test]
fn bolg_erebors_reckoning_pumps_at_each_combat() {
    for active in [P0, P1] {
        let s = Scenario::new()
            .active_player(active)
            .battlefield(P0, &[BOLG_EREBORS_RECKONING, RAGING_GOBLIN, GRIZZLY_BEARS])
            .battlefield(P1, &[RAGING_GOBLIN, HILL_GIANT])
            .build();
        let s = advance_until(&s, |s| {
            s.turn.step == Step::BeginningOfCombat && s.priority.is_some()
        });
        assert_eq!(s.stack.len(), 1);
        let s = resolve_top(&s);
        assert_eq!(pt(&s, bf(&s, P0, &RAGING_GOBLIN)), (3, 3));
        assert_eq!(pt(&s, bf(&s, P0, &BOLG_EREBORS_RECKONING)), (6, 6));
        assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));
        assert_eq!(pt(&s, bf(&s, P1, &HILL_GIANT)), (2, 2));
        assert!(s.find_on_battlefield(P1, &RAGING_GOBLIN).is_none());
    }
}

/// Chief of the Wilds: another Wolf's enters trigger happens twice; each
/// Wolf that enters puts two counters on the Chief, once (its own triggers
/// aren't doubled).
#[test]
fn chief_of_the_wilds_doubles_other_wolves_triggers() {
    let s = Scenario::new()
        .battlefield(P0, &[CHIEF_OF_THE_WILDS])
        .hand(P0, &[FEROCIOUS_PUP])
        .mana(P0, ManaType::Green, 3)
        .build();
    let chief = bf(&s, P0, &CHIEF_OF_THE_WILDS);
    let s = settle(&cast(&s, P0, &FEROCIOUS_PUP, vec![], Payment::from_pool()));
    assert_eq!(count_type(&s, P0, "Wolf"), 4, "two Wolf tokens");
    assert_eq!(plus_counters(&s, chief), 6);
}

/// So does a battle you control's; another creature's doesn't.
#[test]
fn chief_of_the_wilds_doubles_your_battles_triggers() {
    let s = Scenario::new()
        .battlefield(P0, &[CHIEF_OF_THE_WILDS])
        .hand(
            P0,
            &[
                INVASION_OF_REGATHA_DISCIPLES_OF_THE_INFERNO,
                ELVISH_VISIONARY,
            ],
        )
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Green, 2)
        .unknown_library(P0, 5)
        .build();
    let visionary = settle(&cast(
        &s,
        P0,
        &ELVISH_VISIONARY,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(visionary.player(P0).hand.len(), 2, "one card drawn");
    let mut s = resolve_top(&cast(
        &s,
        P0,
        &INVASION_OF_REGATHA_DISCIPLES_OF_THE_INFERNO,
        vec![],
        Payment::from_pool(),
    ));
    while matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    }
    assert_eq!(s.stack.len(), 2);
    assert_eq!(settle(&s).player(P1).life, 12);
}

/// Dáin of the Ancient Halls: damage equal to the Dwarves you control as it
/// resolves (ruling).
#[test]
fn dain_of_the_ancient_halls_counts_dwarves_on_resolution() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[DAIN_OF_THE_ANCIENT_HALLS, DWARVEN_WARRIORS, GRIZZLY_BEARS],
        )
        .battlefield(P1, &[DWARVEN_MINER])
        .build();
    let dain = bf(&s, P0, &DAIN_OF_THE_ANCIENT_HALLS);
    let s = attack(&at_declare_attackers(&s), P0, &[dain], P1);
    assert_eq!(resolve_top(&s).player(P1).life, 18);
    assert!(!s.object(dain).unwrap().tapped);
}

/// Great Goblin, Foul-Hearted: amasses as it enters and as it attacks;
/// Armies have trample.
#[test]
fn great_goblin_foul_hearted_amasses_goblins() {
    let s = Scenario::new()
        .hand(P0, &[GREAT_GOBLIN_FOUL_HEARTED])
        .mana(P0, ManaType::Red, 4)
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &GREAT_GOBLIN_FOUL_HEARTED,
        vec![],
        Payment::from_pool(),
    ));
    let army = |s: &GameState| {
        s.permanents()
            .find(|o| s.characteristics(o.id).unwrap().has_subtype("Army"))
            .unwrap()
            .id
    };
    assert_eq!(pt(&s, army(&s)), (3, 3));
    assert!(s.has_keyword(army(&s), Keyword::Trample));
    assert!(s.characteristics(army(&s)).unwrap().has_subtype("Goblin"));

    let s = Scenario::new()
        .battlefield(P0, &[GREAT_GOBLIN_FOUL_HEARTED])
        .build();
    let me = bf(&s, P0, &GREAT_GOBLIN_FOUL_HEARTED);
    let s = settle(&attack(&at_declare_attackers(&s), P0, &[me], P1));
    assert_eq!(pt(&s, army(&s)), (3, 3));
}

/// Thranduil the Strategist: a land makes an Elf, and other Elves tap for
/// {G} or {U}; he doesn't.
#[test]
fn thranduil_the_strategist_makes_elves_that_tap_for_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[THRANDUIL_THE_STRATEGIST, ELVISH_VISIONARY])
        .battlefield(P1, &[ELVISH_VISIONARY])
        .hand(P0, &[ISLAND])
        .build();
    let s = settle(&play_land(&s, P0, &ISLAND));
    assert_eq!(count_type(&s, P0, "Elf"), 3);
    let mana_ability = |id: ObjectId| {
        s.characteristics(id)
            .unwrap()
            .abilities
            .iter()
            .position(|a| a.is_mana_ability())
    };
    assert_eq!(mana_ability(bf(&s, P0, &THRANDUIL_THE_STRATEGIST)), None);
    assert_eq!(mana_ability(bf(&s, P1, &ELVISH_VISIONARY)), None);
    let elf = bf(&s, P0, &ELVISH_VISIONARY);
    let i = mana_ability(elf).unwrap();
    for color in [ManaType::Green, ManaType::Blue] {
        let s = activate_for_mana(&s, P0, elf, i, Payment::default(), color).unwrap();
        assert_eq!(s.player(P0).mana_pool.get(color), 1);
    }
}
