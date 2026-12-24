//! Neon Dynasty Commander (NEC): red cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

const PLUS: CounterKind = CounterKind::PlusOnePlusOne;

/// How many permanents with that name `player` controls (a token's name is
/// its subtypes plus "Token", rule 111.4).
fn named_count(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| {
            s.object(*id)
                .is_some_and(|o| o.card.name.trim_end_matches(" Token") == name)
        })
        .count()
}

/// Akki Battle Squad: a modified attacker untaps all your modified
/// creatures and gives another combat phase, only once each turn.
#[test]
fn akki_battle_squad_attacks_again() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[AKKI_BATTLE_SQUAD, GRIZZLY_BEARS])
        .battlefield_tapped(P0, &[LLANOWAR_ELVES])
        .counters(P0, &GRIZZLY_BEARS, PLUS, 1)
        .counters(P0, &LLANOWAR_ELVES, PLUS, 1)
        .build();
    let squad = bf(&s, P0, &AKKI_BATTLE_SQUAD);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    assert!(attack(&s, P0, &[squad], P1).stack.is_empty(), "unmodified");
    let s = attack(&s, P0, &[squad, bears], P1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(!s.object(bears).unwrap().tapped && !s.object(elves).unwrap().tapped);
    assert!(s.object(squad).unwrap().tapped, "not modified");
    let s = to_declare_attackers(&s);
    assert_eq!(s.turn.active_player, P0);
    let s = attack(&s, P0, &[bears], P1);
    assert!(s.stack.is_empty(), "once each turn");
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 20 - 6 - 3 - 3);
}

/// Collision of Realms: creatures go to their owners' libraries, and each
/// player who lost a card reveals until a creature card, which enters; one
/// who lost only a token shuffles and gets nothing.
#[test]
fn collision_of_realms_swaps_creatures() {
    let mine = [FOREST, PLAINS, ISLAND, SWAMP, SERRA_ANGEL, SOL_RING];
    let token = CardDefinition::creature_token("Test Soldier", &[], &["Soldier"], 1, 1);
    let build = |scenario: Scenario| {
        plenty(scenario, P0)
            .hand(P0, &[COLLISION_OF_REALMS])
            .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, SOL_RING])
            .library(P0, &mine)
            .library(P1, &[AIR_ELEMENTAL, FOREST, FOREST])
            .build()
    };
    let creatures = |s: &GameState, p| {
        s.permanents_controlled_by(p)
            .into_iter()
            .filter(|id| s.is_creature(*id))
            .count()
    };
    let s = build(Scenario::new().permanent(P1, token));
    let s = play(&s, P0, &COLLISION_OF_REALMS, vec![]);
    assert!(s.pending.is_none());
    assert_eq!((creatures(&s, P0), creatures(&s, P1)), (1, 0));
    // Six cards, two shuffled in, one out.
    assert_eq!(s.player(P0).library.len(), 7);
    assert_eq!(s.player(P1).library.len(), 3);
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());

    // Both lose a card: each gets the only creature card kind they have.
    let s = build(Scenario::new().battlefield(P1, &[AIR_ELEMENTAL, AIR_ELEMENTAL]));
    let s = play(&s, P0, &COLLISION_OF_REALMS, vec![]);
    assert_eq!((creatures(&s, P0), creatures(&s, P1)), (1, 1));
    assert!(s.find_on_battlefield(P1, &AIR_ELEMENTAL).is_some());
    assert_eq!(s.player(P1).library.len(), 4);
}

/// Collision of Realms: the revealed cards that aren't creatures end up
/// under the ones not revealed, and a player with no creatures shuffles too.
#[test]
fn collision_of_realms_puts_the_rest_on_the_bottom() {
    let lands = [
        FOREST,
        PLAINS,
        ISLAND,
        SWAMP,
        MOUNTAIN,
        SOL_RING,
        BONESPLITTER,
        HOWLING_MINE,
    ];
    let ids = |s: &GameState, p: PlayerId| -> Vec<OracleId> {
        s.player(p)
            .library
            .iter()
            .map(|id| s.object(*id).unwrap().card.oracle_id.clone().unwrap())
            .collect()
    };
    // The same shuffles from the same seed, with nothing revealed after.
    let only_shuffles = CardDefinition::sorcery(OracleId::new("test-shuffles"), "Shuffles", "{0}")
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::Shuffle {
                    player: PlayerRef::EachOpponent,
                },
                Effect::PutIntoLibrary {
                    what: Objects::Matching(ObjectFilter::creature()),
                    position: LibraryPosition::Shuffled,
                },
            ]),
        );
    let (mut shuffled, mut buried) = (false, false);
    for seed in 1..=4 {
        let s = plenty(Scenario::new(), P0)
            .seed(seed)
            .hand(P0, &[COLLISION_OF_REALMS])
            .card_in_hand(P0, only_shuffles.clone())
            .battlefield(P0, &[GRIZZLY_BEARS])
            .library(P0, &lands)
            .library(P1, &lands)
            .build();
        let card = s.find_in_hand_named(P0, "Shuffles").unwrap();
        let before = cast_from(&s, P0, card, vec![], Payment::default()).unwrap();
        let before = ids(&resolve_top(&before), P0);
        let s = play(&s, P0, &COLLISION_OF_REALMS, vec![]);
        // The only creature card is the one shuffled in.
        assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
        assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
        let found = before.iter().position(|c| *c == GRIZZLY_BEARS).unwrap();
        let (revealed, below) = (&before[..found], &before[found + 1..]);
        let after = ids(&s, P0);
        assert_eq!(after.len(), 8);
        assert_eq!(&after[..below.len()], below, "not revealed: now on top");
        assert!(revealed.iter().all(|c| after[below.len()..].contains(c)));
        buried |= !revealed.is_empty() && !below.is_empty();
        shuffled |= ids(&s, P1) != lands;
    }
    assert!(buried, "some seed reveals some cards and not others");
    assert!(shuffled, "a player with no creatures shuffles");
}

/// Kami of Celebration: a modified creature attacking exiles the top card,
/// playable this turn; casting it from exile gives a +1/+1 counter.
#[test]
fn kami_of_celebration_plays_from_exile() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[KAMI_OF_CELEBRATION, GRIZZLY_BEARS, MOUNTAIN])
        .counters(P0, &GRIZZLY_BEARS, PLUS, 1)
        .library(P0, &[LIGHTNING_BOLT, FOREST])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let kami = bf(&s, P0, &KAMI_OF_CELEBRATION);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let mountain = bf(&s, P0, &MOUNTAIN);
    let s = attack(&s, P0, &[kami, bears], P1);
    assert_eq!(s.stack.len(), 1, "only the modified one");
    let s = resolve_top(&s);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let face = || vec![Target::Player(P1)];
    let from_hand = cast(&s, P0, &LIGHTNING_BOLT, face(), Payment::tap(&[mountain]));
    assert!(from_hand.pending.is_none(), "not cast from exile");
    let s = cast_from(&s, P0, bolt, face(), Payment::tap(&[mountain])).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(kami)]));
    assert_eq!(pt(&s, kami), (4, 4));
    assert_eq!(resolve_top(&s).player(P1).life, 17);
}

/// Myojin of Roaring Blades: 7 damage to each of up to three targets.
#[test]
fn myojin_of_roaring_blades_deals_seven_to_each() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[MYOJIN_OF_ROARING_BLADES])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL, AIR_ELEMENTAL])
        .build();
    let s = play(&s, P0, &MYOJIN_OF_ROARING_BLADES, vec![]);
    let giant = Target::Object(bf(&s, P1, &HILL_GIANT));
    let angel = Target::Object(bf(&s, P1, &SERRA_ANGEL));
    let air = Target::Object(bf(&s, P1, &AIR_ELEMENTAL));
    let go = |targets| use_ability(&s, P0, &MYOJIN_OF_ROARING_BLADES, "7 damage", targets);
    assert!(go(vec![giant, angel, air, Target::Player(P1)]).is_err());
    assert!(go(vec![giant, giant]).is_err(), "different targets");
    let s = resolve_top(&go(vec![giant, angel, Target::Player(P1)]).unwrap());
    assert_eq!(s.player(P1).life, 13);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s.find_on_battlefield(P1, &AIR_ELEMENTAL).is_some());
}

/// Smoke Spirits' Aid: a Smoke Blessing on each target; when the creature
/// dies it deals 1 damage to its controller and you get a Treasure.
#[test]
fn smoke_spirits_aid_blesses_creatures() {
    let s = plenty(plenty(Scenario::new(), P0), P0)
        .hand(P0, &[SMOKE_SPIRITS_AID, MURDER, MURDER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let targets = vec![Target::Object(bears), Target::Object(giant)];
    let s = cast_x(&s, P0, &SMOKE_SPIRITS_AID, targets, 2, Payment::from_pool());
    let s = resolve_top(&s);
    assert_eq!(named_count(&s, P0, "Smoke Blessing"), 2);
    let blessings: Vec<_> = s
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == "Smoke Blessing")
        .collect();
    let mut hosts: Vec<_> = blessings
        .iter()
        .map(|id| s.object(*id).unwrap().attached_to.unwrap())
        .collect();
    hosts.sort();
    assert_eq!(hosts, vec![bears, giant]);
    assert_eq!(
        s.characteristics(blessings[0]).unwrap().colors,
        vec![Color::Red]
    );
    let s = resolve_stack(&play(&s, P0, &MURDER, vec![Target::Object(giant)]));
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 19));
    assert_eq!(named_count(&s, P0, "Treasure"), 1);
    let s = resolve_stack(&play(&s, P0, &MURDER, vec![Target::Object(bears)]));
    assert_eq!((s.player(P0).life, s.player(P1).life), (19, 19));
    assert_eq!(named_count(&s, P0, "Treasure"), 2);
    assert_eq!(named_count(&s, P0, "Smoke Blessing"), 0);
}

/// Unquenchable Fury: the enchanted creature burns the defending player for
/// the cards in their hand, and the Aura comes back to your hand.
#[test]
fn unquenchable_fury_burns_for_the_hand() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[MURDER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &UNQUENCHABLE_FURY, P0, &GRIZZLY_BEARS)
        .unknown_hand(P0, 1)
        .unknown_hand(P1, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let hit = attack(&to_declare_attackers(&s), P0, &[bears], P1);
    assert_eq!(resolve_top(&hit).player(P1).life, 17);
    let s = resolve_stack(&play(&s, P0, &MURDER, vec![Target::Object(bears)]));
    assert!(s.find_in_hand(P0, &UNQUENCHABLE_FURY).is_some());
}

/// Collision of Realms: a creature is shuffled into its owner's library,
/// whoever controls it, and its owner gets the creature card revealed.
#[test]
fn collision_of_realms_goes_by_owner() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[COLLISION_OF_REALMS, ACT_OF_TREASON])
        .battlefield(P1, &[HILL_GIANT])
        .library(P0, &[SERRA_ANGEL])
        .library(P1, &[FOREST, FOREST])
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = play(&s, P0, &ACT_OF_TREASON, vec![Target::Object(giant)]);
    assert_eq!(s.object(giant).unwrap().controller, P0);
    let s = play(&s, P0, &COLLISION_OF_REALMS, vec![]);
    bf(&s, P1, &HILL_GIANT);
    assert!(s.permanents_controlled_by(P0).is_empty());
    assert_eq!(s.player(P1).library.len(), 2);
}
