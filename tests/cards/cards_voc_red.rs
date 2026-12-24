//! Crimson Vow Commander (VOC): red cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Resolves the stack until a decision is pending or it's empty.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// `player`'s tokens of that name.
fn tokens(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.is_token && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

// ----- Arterial Alchemy --------------------------------------------------

fn alchemy() -> (GameState, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[ARTERIAL_ALCHEMY, ARTERIAL_ALCHEMY, DISENCHANT])
        .mana(P0, ManaType::Red, 9)
        .mana(P0, ManaType::White, 2)
        .build();
    let s = settle(&play(&s, P0, &ARTERIAL_ALCHEMY, vec![]));
    let bloods = tokens(&s, P0, "Blood Token");
    assert_eq!(bloods.len(), 1, "one opponent");
    let blood = bloods[0];
    let c = s.characteristics(blood).unwrap();
    assert!(c.has_subtype("Equipment") && c.has_subtype("Blood"));
    let i = ability_index(&s, blood, "Equip");
    let bears = Target::Object(bf(&s, P0, &GRIZZLY_BEARS));
    let s = resolve_top(&activate(&s, P0, blood, i, vec![bears], Payment::from_pool()).unwrap());
    (s, blood)
}

/// Arterial Alchemy: a Blood token is an Equipment with +2/+0 and equip {2};
/// with the enchantment gone it's no Equipment and becomes unattached.
#[test]
fn arterial_alchemy_makes_blood_equipment() {
    let (s, blood) = alchemy();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, bears), (4, 2));
    // It still is what it was.
    ability_index(&s, blood, "Discard a card");
    let aa = Target::Object(bf(&s, P0, &ARTERIAL_ALCHEMY));
    let s = play(&s, P0, &DISENCHANT, vec![aa]);
    assert_eq!(pt(&s, bears), (2, 2));
    let o = s.object(blood).unwrap();
    assert!(o.attached_to.is_none());
    assert!(!s.characteristics(blood).unwrap().has_subtype("Equipment"));
}

/// Arterial Alchemy's ruling: two of them give +4/+0, and equip is still
/// {2}.
#[test]
fn two_arterial_alchemies_add_up() {
    let (s, _) = alchemy();
    let s = settle(&play(&s, P0, &ARTERIAL_ALCHEMY, vec![]));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, bears), (6, 2));
}

// ----- Imposing Grandeur -------------------------------------------------

/// Imposing Grandeur: each player may discard their hand; with no commander
/// they draw nothing.
#[test]
fn imposing_grandeur_without_commanders() {
    let s = pool_for(Scenario::new(), P0, "{4}{R}")
        .hand(P0, &[IMPOSING_GRANDEUR, FOREST])
        .hand(P1, &[FOREST, SWAMP])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = play(&s, P0, &IMPOSING_GRANDEUR, vec![]);
    let s = option(&s, P0, 0);
    let s = option(&s, P1, 1);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.player(P1).hand.is_empty());
    assert_eq!(s.player(P1).graveyard.len(), 2);
    assert_eq!(s.player(P1).library.len(), 3);
}

// ----- Midnight Arsonist -------------------------------------------------

/// Midnight Arsonist: up to as many artifacts as you control Vampires
/// (itself included), none with a mana ability.
#[test]
fn midnight_arsonist_destroys_artifacts_without_mana_abilities() {
    let s = pool_for(Scenario::new(), P0, "{3}{R}")
        .battlefield(P0, &[CHILD_OF_NIGHT])
        .battlefield(P1, &[ORNITHOPTER, BONESPLITTER, ICY_MANIPULATOR, SOL_RING])
        .hand(P0, &[MIDNIGHT_ARSONIST])
        .build();
    let id = |c: &OracleId| Target::Object(bf(&s, P1, c));
    let (thopter, bone, icy, ring) = (
        id(&ORNITHOPTER),
        id(&BONESPLITTER),
        id(&ICY_MANIPULATOR),
        id(&SOL_RING),
    );
    let entered = play(&s, P0, &MIDNIGHT_ARSONIST, vec![]);
    let refused = |targets: Vec<Target>| {
        apply(
            &entered,
            GameAction::ChooseTargets {
                player: P0,
                targets,
            },
            &ApplyFlags::NONE,
        )
        .is_err()
    };
    assert!(refused(vec![ring]));
    assert!(refused(vec![thopter, bone, icy]));
    let s = resolve_top(&choose_targets(&entered, P0, vec![thopter, bone]));
    assert!(s.find_on_battlefield(P1, &ORNITHOPTER).is_none());
    assert!(s.find_on_battlefield(P1, &BONESPLITTER).is_none());
    assert!(s.find_on_battlefield(P1, &ICY_MANIPULATOR).is_some());
    let none = resolve_top(&choose_targets(&entered, P0, vec![]));
    assert!(none.find_on_battlefield(P1, &ORNITHOPTER).is_some());
}

/// Rule 101.4: each player decides, the active player first, before anyone
/// discards.
#[test]
fn imposing_grandeur_is_decided_before_any_discard() {
    let s = pool_for(Scenario::new(), P0, "{4}{R}")
        .hand(P0, &[IMPOSING_GRANDEUR, FOREST])
        .hand(P1, &[SWAMP])
        .build();
    let s = option(&play(&s, P0, &IMPOSING_GRANDEUR, vec![]), P0, 1);
    assert_eq!(s.player(P0).hand.len(), 1);
    let s = option(&s, P1, 1);
    assert!(s.player(P0).hand.is_empty() && s.player(P1).hand.is_empty());
}

// ----- Laurine, the Diversion --------------------------------------------

/// Laurine: partner with Kamber: the target player may find it.
#[test]
fn laurine_partner_with_finds_kamber() {
    let s = pool_for(Scenario::new(), P0, "{2}{R}")
        .hand(P0, &[LAURINE_THE_DIVERSION])
        .library(P0, &[FOREST, KAMBER_THE_PLUNDERER])
        .build();
    let s = play(&s, P0, &LAURINE_THE_DIVERSION, vec![]);
    let laurine = bf(&s, P0, &LAURINE_THE_DIVERSION);
    assert!(s.has_keyword(laurine, Keyword::Partner));
    assert!(s.has_keyword(laurine, Keyword::FirstStrike));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P0)]));
    let declined = option(&s, P0, 0);
    assert!(declined.player(P0).hand.is_empty() && declined.pending.is_none());
    let s = option(&s, P0, 1);
    let kamber = find_in_library(&s, P0, &KAMBER_THE_PLUNDERER).unwrap();
    let s = choose(&s, P0, vec![kamber]);
    assert!(s.find_in_hand(P0, &KAMBER_THE_PLUNDERER).is_some());
}

/// Laurine: {2} and an artifact or creature, not a land, goads a creature.
#[test]
fn laurine_goads_for_a_sacrifice() {
    let s = Scenario::new()
        .battlefield(P0, &[LAURINE_THE_DIVERSION, SOL_RING, FOREST])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 2)
        .unknown_library(P1, 5)
        .build();
    let laurine = bf(&s, P0, &LAURINE_THE_DIVERSION);
    let giant = bf(&s, P1, &HILL_GIANT);
    let i = ability_index(&s, laurine, "Goad target");
    let go = |paid: OracleId| {
        let cost = sacrificing(bf(&s, P0, &paid));
        activate(&s, P0, laurine, i, vec![Target::Object(giant)], cost)
    };
    assert!(go(FOREST).is_err());
    let s = resolve_top(&go(SOL_RING).unwrap());
    assert!(s.find_in_graveyard(P0, &SOL_RING).is_some());
    assert_eq!(s.goaders(giant), vec![P0]);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(try_declare_attack(&s, P1, &[], P0).is_err());
    assert!(try_declare_attack(&s, P1, &[giant], P0).is_ok());
}

/// Rulings: triggered mana abilities (605.1b) count too: Extraplanar Lens
/// isn't an artifact without mana abilities.
#[test]
fn midnight_arsonist_spares_triggered_mana_abilities() {
    let s = pool_for(Scenario::new(), P0, "{3}{R}")
        .battlefield(P1, &[EXTRAPLANAR_LENS, ORNITHOPTER])
        .hand(P0, &[MIDNIGHT_ARSONIST])
        .build();
    let (lens, thopter) = (bf(&s, P1, &EXTRAPLANAR_LENS), bf(&s, P1, &ORNITHOPTER));
    let entered = play(&s, P0, &MIDNIGHT_ARSONIST, vec![]);
    let choose = |id: ObjectId| {
        let action = GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(id)],
        };
        apply(&entered, action, &ApplyFlags::NONE)
    };
    assert!(choose(lens).is_err());
    assert!(choose(thopter).is_ok());
}

// ----- Mirage Phalanx ----------------------------------------------------

/// Mirage Phalanx: paired, both creatures make a hasty copy of themselves
/// at the beginning of combat on your turn, exiled at end of combat; the
/// Phalanx's copy has no soulbond, so nothing asks to pair it.
#[test]
fn mirage_phalanx_copies_both_paired_creatures() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[MIRAGE_PHALANX])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .unknown_library(P1, 5)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&play(&s, P0, &MIRAGE_PHALANX, vec![]));
    let unpaired = choose(&s, P0, vec![]);
    let unpaired = advance_until(&unpaired, |s| s.turn.step == Step::BeginningOfCombat);
    assert!(unpaired.stack.is_empty(), "not paired");
    let s = choose(&s, P0, vec![bears]);
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    assert_eq!(s.stack.len(), 2, "each of those creatures");
    let s = settle(&s);
    assert!(s.pending.is_none(), "neither token has soulbond");
    let copies = [
        tokens(&s, P0, "Mirage Phalanx"),
        tokens(&s, P0, "Grizzly Bears"),
    ];
    for tokens in &copies {
        assert_eq!(tokens.len(), 1);
        assert!(s.has_keyword(tokens[0], Keyword::Haste));
        let soulbond = |a: &Ability| KeywordAbility::Soulbond.is(a);
        assert!(!s.ability_list(tokens[0]).iter().any(soulbond));
    }
    let phalanx = copies[0][0];
    assert_eq!(pt(&s, phalanx), (4, 4));
    assert!(!s.has_keyword(bf(&s, P0, &GRIZZLY_BEARS), Keyword::Haste));
    let s = advance_until(&s, |s| s.pending.is_some());
    let s = attack(&s, P0, &[phalanx], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 16);
    assert!(tokens(&s, P0, "Mirage Phalanx").is_empty());
    assert!(tokens(&s, P0, "Grizzly Bears").is_empty());
    assert!(s.find_on_battlefield(P0, &MIRAGE_PHALANX).is_some());
}

/// Imposing Grandeur: were every card a commander, each player's greatest on
/// the battlefield or in the command zone, in no other zone.
#[test]
fn imposing_grandeur_counts_the_command_zone() {
    let s = pool_for(Scenario::new(), P0, "{4}{R}")
        .card_in_hand(P0, with_commanders(&IMPOSING_GRANDEUR))
        .command_zone(P0, &[HILL_GIANT])
        .battlefield(P0, &[FOREST])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .graveyard(P1, &[HILL_GIANT])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let s = play(&s, P0, &IMPOSING_GRANDEUR, vec![]);
    let s = option(&option(&s, P0, 1), P1, 1);
    assert_eq!((s.player(P0).hand.len(), s.player(P1).hand.len()), (4, 1));
}
