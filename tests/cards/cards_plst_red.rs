//! The List (PLST): red cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// How many permanents called `name` the player controls.
fn count_named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

// ----- Rionya, Fire Dancer -----------------------------------------------------------------

/// One copy, and one more for each instant and sorcery cast, those cast in
/// response included; hasty, and exiled at the end step.
#[test]
fn rionya_copies_another_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[RIONYA_FIRE_DANCER, HILL_GIANT])
        .hand(P0, &[SHOCK, LIGHTNING_BOLT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    let s = play(&s, P0, &SHOCK, vec![Target::Player(P1)]);
    let asked = advance_until(&s, |s| s.pending.is_some());
    let itself = GameAction::ChooseTargets {
        player: P0,
        targets: vec![obj(bf(&s, P0, &RIONYA_FIRE_DANCER))],
    };
    assert!(apply(&asked, itself, &ApplyFlags::NONE).is_err());
    let s = choose_targets(&asked, P0, vec![obj(bf(&s, P0, &HILL_GIANT))]);
    let s = Scenario::new().mana(P0, ManaType::Red, 1).add_to(&s);
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(count_named(&s, P0, "Hill Giant"), 4);
    let copies: Vec<ObjectId> = s
        .find_all_on_battlefield(P0, &HILL_GIANT)
        .into_iter()
        .filter(|id| s.has_keyword(*id, Keyword::Haste))
        .collect();
    assert_eq!(copies.len(), 3);
    let s = through_end_step(&s);
    assert_eq!(count_named(&s, P0, "Hill Giant"), 1);
}

// ----- Ruin Grinder ------------------------------------------------------------------------

/// Its death trigger, resolving, on P0's turn.
fn grinder_dies() -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[RUIN_GRINDER])
        .hand(P0, &[MURDER, FOREST, FOREST])
        .hand(P1, &[SHOCK])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .mana(P0, ManaType::Black, 3)
        .build();
    let grinder = bf(&s, P0, &RUIN_GRINDER);
    resolve_top(&play(&s, P0, &MURDER, vec![obj(grinder)]))
}

/// The active player says first, and nothing is discarded until both have.
#[test]
fn ruin_grinder_asks_each_player() {
    let s = grinder_dies();
    let hands = |s: &GameState| (s.player(P0).hand.len(), s.player(P1).hand.len());
    let first = option(&s, P0, 1);
    assert_eq!(hands(&first), (2, 1));
    let both = option(&first, P1, 1);
    assert_eq!(hands(&both), (7, 7));
    assert!(both.find_in_graveyard(P1, &SHOCK).is_some());
    let mine = option(&first, P1, 0);
    assert_eq!(hands(&mine), (7, 1));
    let theirs = option(&option(&s, P0, 0), P1, 1);
    assert_eq!(hands(&theirs), (2, 7));
    let neither = option(&option(&s, P0, 0), P1, 0);
    assert_eq!(hands(&neither), (2, 1));
}

/// A player with no cards in hand may still draw seven; on the opponent's
/// turn, the opponent answers first.
#[test]
fn ruin_grinder_on_the_opponents_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[RUIN_GRINDER])
        .hand(P1, &[MURDER])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .mana(P1, ManaType::Black, 3)
        .build();
    let grinder = bf(&s, P0, &RUIN_GRINDER);
    let s = resolve_top(&play(&s, P1, &MURDER, vec![obj(grinder)]));
    let s = option(&option(&s, P1, 1), P0, 1);
    assert_eq!((s.player(P0).hand.len(), s.player(P1).hand.len()), (7, 7));
}

#[test]
fn ruin_grinder_mountaincycles() {
    let s = Scenario::new()
        .hand(P0, &[RUIN_GRINDER])
        .library(P0, &[FOREST, STEAM_VENTS, MOUNTAIN])
        .mana(P0, ManaType::Red, 2)
        .build();
    let id = s.find_in_hand(P0, &RUIN_GRINDER).unwrap();
    let i = ability_index(&s, id, "Cycling");
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    let vents = find_in_library(&s, P0, &STEAM_VENTS).unwrap();
    let s = choose(&s, P0, vec![vents]);
    assert!(s.find_in_hand(P0, &STEAM_VENTS).is_some());
}

// ----- Share the Spoils --------------------------------------------------------------------

/// Share the Spoils has just entered on P0's turn: Shock and Bears exiled.
fn spoils() -> GameState {
    let s = Scenario::new()
        .hand(P0, &[SHARE_THE_SPOILS])
        .library(P0, &[SHOCK, FOREST, HILL_GIANT, FOREST, FOREST])
        .library(P1, &[GRIZZLY_BEARS, LIGHTNING_BOLT, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Red, 2)
        .build();
    resolve_top(&play(&s, P0, &SHARE_THE_SPOILS, vec![]))
}

/// The active player plays one card, with any mana, and exiles another; then
/// no more that turn.
#[test]
fn share_the_spoils_allows_one_card_a_turn() {
    let s = spoils();
    let shock = exiled(&s, &SHOCK);
    let bears = exiled(&s, &GRIZZLY_BEARS);
    let s = Scenario::new()
        .mana(P0, ManaType::White, 9)
        .mana(P1, ManaType::Red, 1)
        .add_to(&s);
    let face = vec![Target::Player(P1)];
    // Not the other player, though an instant.
    let theirs = act(&s, GameAction::pass(P0));
    assert!(cast_from(&theirs, P1, shock, face.clone(), Payment::from_pool()).is_err());
    let s = cast_from(&s, P0, bears, vec![], Payment::from_pool()).unwrap();
    // "When they do": their own next card joins the spoils.
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let forest = exiled(&s, &FOREST);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(cast_from(&s, P0, shock, face, Payment::from_pool()).is_err());
    let land = GameAction::play_land(P0, forest).build();
    assert!(apply(&s, land, &ApplyFlags::NONE).is_err());
}

/// On the opponent's turn it's the opponent who may, with any mana too, a
/// land counting as their card for the turn.
#[test]
fn share_the_spoils_on_the_opponents_turn() {
    let s = spoils();
    let shock = exiled(&s, &SHOCK);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::Blue, 2)
        .add_to(&s);
    let mine = act(&s, GameAction::pass(P1));
    let at = |p| vec![Target::Player(p)];
    assert!(cast_from(&mine, P0, shock, at(P1), Payment::from_pool()).is_err());
    let s = resolve_stack(&cast_from(&s, P1, shock, at(P0), Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 18);
    let theirs = s
        .exile
        .iter()
        .filter(|id| s.object(**id).unwrap().owner == P1);
    assert_eq!(theirs.count(), 2, "Bears and P1's next card");
    // Next turn it's P0's again, once: a land, then no spell.
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    let land = exiled(&s, &FOREST);
    let s = resolve_stack(&act(&s, GameAction::play_land(P0, land).build()));
    let s = Scenario::new().mana(P0, ManaType::Green, 2).add_to(&s);
    let bears = exiled(&s, &GRIZZLY_BEARS);
    assert!(cast_from(&s, P0, bears, vec![], Payment::from_pool()).is_err());
}

/// Once it's gone, nobody may play the cards.
#[test]
fn share_the_spoils_ends_as_it_leaves() {
    let s = spoils();
    let s = Scenario::new()
        .hand(P0, &[DISENCHANT])
        .mana(P0, ManaType::White, 2)
        .add_to(&s);
    let it = obj(bf(&s, P0, &SHARE_THE_SPOILS));
    let s = play(&s, P0, &DISENCHANT, vec![it]);
    let s = Scenario::new().mana(P0, ManaType::Green, 2).add_to(&s);
    let bears = exiled(&s, &GRIZZLY_BEARS);
    assert!(cast_from(&s, P0, bears, vec![], Payment::from_pool()).is_err());
}

// ----- Komainu Battle Armor ----------------------------------------------------------------

/// Komainu Battle Armor hits as a creature with menace: each creature that
/// player controls is goaded, not yours.
#[test]
fn komainu_goads_everything_as_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[KOMAINU_BATTLE_ARMOR, SERRA_ANGEL])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let me = bf(&s, P0, &KOMAINU_BATTLE_ARMOR);
    assert!(s.has_keyword(me, Keyword::Menace));
    let s = resolve_stack(&hit_unblocked(&s, me));
    assert_eq!(s.player(P1).life, 18);
    for card in [HILL_GIANT, GRIZZLY_BEARS] {
        assert_eq!(s.goaders(bf(&s, P1, &card)), vec![P0]);
    }
    assert!(s.goaders(bf(&s, P0, &SERRA_ANGEL)).is_empty());
}

/// Reconfigured, it isn't a creature, and the equipped creature gets +2/+2
/// and menace and goads.
#[test]
fn komainu_goads_through_the_equipped_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[KOMAINU_BATTLE_ARMOR, SERRA_ANGEL])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let me = bf(&s, P0, &KOMAINU_BATTLE_ARMOR);
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let onto = vec![obj(angel)];
    let s = use_ability(&s, P0, &KOMAINU_BATTLE_ARMOR, "Reconfigure", onto).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.object(me).unwrap().attached_to, Some(angel));
    assert!(!s.is_creature(me));
    assert_eq!(pt(&s, angel), (6, 6));
    assert!(s.has_keyword(angel, Keyword::Menace));
    let s = hit_unblocked(&s, angel);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.goaders(bf(&s, P1, &HILL_GIANT)), vec![P0]);
}

fn on(id: ObjectId) -> Target {
    Target::Object(id)
}

/// Only creatures that entered this turn, as they are now, and yours.
#[test]
fn alena_counts_the_strongest_creature_of_the_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[ALENA_KESSIG_TRAPPER, HILL_GIANT])
        .hand(P0, &[GRIZZLY_BEARS, ORNITHOPTER])
        .mana(P0, ManaType::Green, 2)
        .build();
    let alena = bf(&s, P0, &ALENA_KESSIG_TRAPPER);
    let red = |s: &GameState| {
        let i = s
            .abilities_of(alena)
            .iter()
            .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
            .unwrap();
        let s = activate(s, P0, alena, i, vec![], Payment::default()).unwrap();
        assert!(s.stack.is_empty() && s.object(alena).unwrap().tapped);
        s.player(P0).mana_pool.get(ManaType::Red)
    };
    assert_eq!(red(&s), 0);
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    let s = play(&s, P0, &ORNITHOPTER, vec![]);
    assert_eq!(red(&s), 2);
}

#[test]
fn coastline_marauders_grow_for_the_defenders_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[COASTLINE_MARAUDERS, MOUNTAIN])
        .battlefield(P1, &[FOREST, FOREST, FOREST, SOL_RING])
        .step(Step::DeclareAttackers)
        .build();
    let marauders = bf(&s, P0, &COASTLINE_MARAUDERS);
    let s = resolve_top(&attack(&s, P0, &[marauders], P1));
    assert_eq!(pt(&s, marauders), (3, 3));
}

/// The damage is dealt even if the Swordjack is gone, but not if it stopped
/// attacking (ruling).
#[test]
fn fathom_fleet_swordjack_damages_what_it_attacks() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                FATHOM_FLEET_SWORDJACK,
                SOL_RING,
                ORNITHOPTER,
                RECONNAISSANCE,
            ],
        )
        .battlefield(P1, &[SOL_RING, CHANDRA_FIRE_ARTISAN])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .step(Step::DeclareAttackers)
        .build();
    let jack = bf(&s, P0, &FATHOM_FLEET_SWORDJACK);
    let attacking = attack(&s, P0, &[jack], P1);
    assert_eq!(resolve_top(&attacking).player(P1).life, 18);
    let gone = play(&attacking, P0, &LIGHTNING_BOLT, vec![on(jack)]);
    assert!(
        gone.find_on_battlefield(P0, &FATHOM_FLEET_SWORDJACK)
            .is_none()
    );
    assert_eq!(resolve_top(&gone).player(P1).life, 18);
    let removed = use_ability(&attacking, P0, &RECONNAISSANCE, "Remove", vec![on(jack)]);
    let left = resolve_stack(&removed.unwrap());
    assert!(
        left.find_on_battlefield(P0, &FATHOM_FLEET_SWORDJACK)
            .is_some()
    );
    assert_eq!(left.player(P1).life, 20);
    // At a planeswalker: she loses the loyalty, not the player life.
    let chandra = bf(&s, P1, &CHANDRA_FIRE_ARTISAN);
    let at_her = vec![AttackDeclaration {
        attacker: jack,
        target: AttackTarget::Planeswalker(chandra),
    }];
    let s = resolve_top(&act(&s, GameAction::declare_attackers(P0, at_her).build()));
    assert_eq!(s.player(P1).life, 20);
    let loyalty = s.object(chandra).unwrap().counter(&CounterKind::Loyalty);
    assert_eq!(loyalty, 2);
}

#[test]
fn impulsive_pilferer_leaves_a_treasure() {
    let s = Scenario::new()
        .battlefield(P0, &[IMPULSIVE_PILFERER])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let pilferer = bf(&s, P0, &IMPULSIVE_PILFERER);
    let s = resolve_stack(&play(&s, P0, &SHOCK, vec![on(pilferer)]));
    let left = s.permanents_controlled_by(P0);
    assert_eq!(left.len(), 1);
    assert!(s.characteristics(left[0]).unwrap().has_subtype("Treasure"));
}

/// A creature that isn't a commander doesn't trigger it.
#[test]
fn kediss_watches_commanders_only() {
    let s = Scenario::new()
        .battlefield(P0, &[KEDISS_EMBERCLAW_FAMILIAR])
        .build();
    let s = hit_unblocked(&s, bf(&s, P0, &KEDISS_EMBERCLAW_FAMILIAR));
    assert_eq!(s.player(P1).life, 19);
    assert!(s.stack.is_empty());
}

/// Won: a copy, which may be aimed elsewhere, resolves first. Lost: the
/// spell goes back to hand.
#[test]
fn krark_copies_or_returns_the_spell() {
    let mut seen = [false; 2];
    for seed in 0..16 {
        let s = Scenario::new()
            .seed(seed)
            .battlefield(P0, &[KRARK_THE_THUMBLESS])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1)
            .build();
        let giant = bf(&s, P1, &HILL_GIANT);
        let face = vec![Target::Player(P1)];
        let s = cast(&s, P0, &LIGHTNING_BOLT, face, Payment::from_pool());
        assert_eq!(s.stack.len(), 2);
        let s = resolve_top(&s);
        let won = s.find_in_hand(P0, &LIGHTNING_BOLT).is_none();
        seen[usize::from(won)] = true;
        if won {
            let s = resolve_top(&choose_targets(&s, P0, vec![on(giant)]));
            assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
            assert_eq!((s.stack.len(), s.player(P1).life), (1, 20));
            assert_eq!(resolve_top(&s).player(P1).life, 17);
        } else {
            assert!(s.stack.is_empty() && s.pending.is_none());
            assert_eq!(s.player(P1).life, 20);
        }
    }
    assert_eq!(seen, [true, true]);
}

/// With the spell countered first, a win still copies it, and a loss leaves
/// the card in the graveyard.
#[test]
fn krark_and_a_countered_spell() {
    let mut seen = [false; 2];
    for seed in 0..16 {
        let s = Scenario::new()
            .seed(seed)
            .battlefield(P0, &[KRARK_THE_THUMBLESS])
            .hand(P0, &[LIGHTNING_BOLT])
            .hand(P1, &[COUNTERSPELL])
            .mana(P0, ManaType::Red, 1)
            .mana(P1, ManaType::Blue, 2)
            .build();
        let face = vec![Target::Player(P1)];
        let s = cast(&s, P0, &LIGHTNING_BOLT, face.clone(), Payment::from_pool());
        let bolt = spell_at(&s, 0);
        let s = act(&s, GameAction::pass(P0));
        let s = play(&s, P1, &COUNTERSPELL, vec![on(bolt)]);
        assert_eq!(s.stack.len(), 1);
        let mut s = resolve_top(&s);
        assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
        let won = s.pending.is_some();
        seen[usize::from(won)] = true;
        if won {
            s = resolve_top(&choose_targets(&s, P0, face));
        }
        assert!(s.stack.is_empty());
        assert_eq!(s.player(P1).life, if won { 17 } else { 20 });
    }
    assert_eq!(seen, [true, true]);
}

/// The Rock's ability is the equipped creature's: a protection from red
/// creature can be hit by a green one, and only the Rock is sacrificed.
#[test]
fn toggo_makes_rocks_to_throw() {
    let s = Scenario::new()
        .battlefield(P0, &[TOGGO_GOBLIN_WEAPONSMITH, GRIZZLY_BEARS])
        .battlefield(P1, &[SILVER_KNIGHT])
        .hand(P0, &[MOUNTAIN])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let knight = bf(&s, P1, &SILVER_KNIGHT);
    let s = resolve_top(&play_land(&s, P0, &MOUNTAIN));
    let rock = s
        .permanents_controlled_by(P0)
        .into_iter()
        .find(|id| s.characteristics(*id).unwrap().has_subtype("Equipment"))
        .unwrap();
    let equip = ability_index(&s, rock, "Equip");
    let pool = Payment::from_pool;
    let s = resolve_top(&activate(&s, P0, rock, equip, vec![on(bears)], pool()).unwrap());
    let i = ability_index(&s, bears, "Sacrifice Rock");
    let s = activate(&s, P0, bears, i, vec![on(knight)], sacrificing(rock)).unwrap();
    assert!(s.object(bears).unwrap().tapped);
    assert!(!s.permanents_controlled_by(P0).contains(&rock));
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &SILVER_KNIGHT).is_some());
}

/// X counts every spell cast this turn as it resolves: one before it, itself,
/// and the one its cascade cast.
#[test]
fn volcanic_torrent_counts_the_turns_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[SHIVAN_DRAGON, HILL_GIANT, CHANDRA_FIRE_ARTISAN])
        .hand(P0, &[ORNITHOPTER, VOLCANIC_TORRENT])
        .library(P0, &[FOREST, GRIZZLY_BEARS, MOUNTAIN])
        .mana(P0, ManaType::Red, 5)
        .build();
    let dragon = bf(&s, P1, &SHIVAN_DRAGON);
    let s = play(&s, P0, &ORNITHOPTER, vec![]);
    let s = cast(&s, P0, &VOLCANIC_TORRENT, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let bears = exiled(&s, &GRIZZLY_BEARS);
    let s = resolve_top(&cast_from(&s, P0, bears, vec![], free()).unwrap());
    let s = resolve_stack(&s);
    assert_eq!(s.object(dragon).unwrap().damage, 3);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    let chandra = bf(&s, P1, &CHANDRA_FIRE_ARTISAN);
    let loyalty = s.object(chandra).unwrap().counter(&CounterKind::Loyalty);
    assert_eq!(loyalty, 1);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert_eq!(s.player(P1).life, 20);
}

/// Your creatures attack at once, and so could no creature of the opponent's
/// attacking you.
#[test]
fn frenzied_saddlebrute_hurries_attacks_on_your_opponents() {
    for (player, attacks) in [(P0, true), (P1, false)] {
        let s = Scenario::new()
            .active_player(player)
            .battlefield(P0, &[FRENZIED_SADDLEBRUTE])
            .hand(player, &[GRIZZLY_BEARS])
            .mana(player, ManaType::Green, 2)
            .build();
        let s = play(&s, player, &GRIZZLY_BEARS, vec![]);
        let bears = bf(&s, player, &GRIZZLY_BEARS);
        let s = advance_until(&s, |s| s.turn.step == Step::DeclareAttackers);
        let defender = s.opponents(player)[0];
        let declared = try_declare_attack(&s, player, &[bears], defender);
        assert_eq!(declared.is_ok(), attacks);
        // {T} abilities still wait (302.6).
        assert!(!s.has_keyword(bears, Keyword::Haste));
    }
}

fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

/// Casts the card from the pool; it's left on the stack.
fn cast_pool(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    cast(s, P0, card, targets, Payment::from_pool())
}

/// Player 0 declaring attackers with these creatures, with mana of every
/// kind.
fn attacking(cards: &[OracleId]) -> Scenario {
    plenty(
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, cards)
            .unknown_library(P0, 9)
            .unknown_library(P1, 9),
        P0,
    )
}

// ----- Frontline Heroism ---------------------------------------------------------

/// "When this enchantment enters, create a 1/1 red Soldier creature token
/// with haste."
#[test]
fn frontline_heroism_brings_a_soldier() {
    let s = plenty(Scenario::new().hand(P0, &[FRONTLINE_HEROISM]), P0).build();
    let s = resolve_top(&play(&s, P0, &FRONTLINE_HEROISM, vec![]));
    let soldiers = tokens_named(&s, P0, "Soldier Token");
    assert_eq!(soldiers.len(), 1);
    assert_eq!(pt(&s, soldiers[0]), (1, 1));
    assert!(s.has_keyword(soldiers[0], Keyword::Haste));
}

/// "Whenever you cast a spell that targets only a single creature you
/// control, create a 1/1 red Soldier creature token with haste, then copy
/// that spell. The copy targets that token."
#[test]
fn frontline_heroism_copies_the_spell_for_the_soldier() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[FRONTLINE_HEROISM, GRIZZLY_BEARS, HILL_GIANT])
            .battlefield(P1, &[GOBLIN_PIKER])
            .hand(P0, &[GIANT_GROWTH, HOLY_STRENGTH, HEARTS_ON_FIRE]),
        P0,
    )
    .build();
    let at = |ids: &[ObjectId]| ids.iter().map(|id| Target::Object(*id)).collect::<Vec<_>>();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let piker = bf(&s, P1, &GOBLIN_PIKER);
    assert_eq!(cast_pool(&s, &GIANT_GROWTH, at(&[piker])).stack.len(), 1);
    let two = cast_pool(&s, &HEARTS_ON_FIRE, at(&[bears, giant]));
    assert_eq!(two.stack.len(), 1);

    let grown = resolve_top(&cast_pool(&s, &GIANT_GROWTH, at(&[bears])));
    let soldier = tokens_named(&grown, P0, "Soldier Token")[0];
    // The copy, above the spell it copied.
    assert_eq!(grown.stack.len(), 2);
    let grown = resolve_top(&grown);
    assert_eq!(pt(&grown, soldier), (4, 4));
    assert_eq!(pt(&grown, bears), (2, 2));
    let grown = resolve_top(&grown);
    assert_eq!(pt(&grown, bears), (5, 5));
    assert_eq!(tokens_named(&grown, P0, "Soldier Token").len(), 1);

    // A copy of an Aura becomes a token on the Soldier (its ruling).
    let s = resolve_top(&cast_pool(&s, &HOLY_STRENGTH, at(&[bears])));
    let s = resolve_top(&resolve_top(&s));
    let soldier = tokens_named(&s, P0, "Soldier Token")[0];
    assert_eq!(pt(&s, soldier), (2, 3));
    assert_eq!(pt(&s, bears), (3, 4));
    assert_eq!(tokens_named(&s, P0, "Holy Strength").len(), 1);
}

// ----- General Kreat, the Boltbringer --------------------------------------------

/// "Whenever one or more Goblins you control attack, create a 1/1 red Goblin
/// creature token that's tapped and attacking. Whenever another creature you
/// control enters, General Kreat deals 1 damage to each opponent."
#[test]
fn general_kreat_the_boltbringer_rallies_goblins() {
    let s = attacking(&[GENERAL_KREAT_THE_BOLTBRINGER, GOBLIN_PIKER, GRIZZLY_BEARS]).build();
    let kreat = bf(&s, P0, &GENERAL_KREAT_THE_BOLTBRINGER);
    let piker = bf(&s, P0, &GOBLIN_PIKER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(attack(&s, P0, &[bears], P1).stack.is_empty());
    let s = attack(&s, P0, &[kreat, piker], P1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let goblins = tokens_named(&s, P0, "Goblin Token");
    assert_eq!(goblins.len(), 1);
    assert!(s.object(goblins[0]).unwrap().tapped);
    let attackers = s.objects_matching(&ObjectFilter::creature().attacking(), P0, None);
    assert!(attackers.contains(&goblins[0]));
    // The token entered; it wasn't declared, so no second token.
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    assert!(s.stack.is_empty());
}

// ----- Gornog, the Red Reaper ----------------------------------------------------

/// "Cowards can't block Warriors. Whenever one or more Warriors you control
/// attack a player, target creature that player controls becomes a Coward.
/// Attacking Warriors you control get +X/+0, where X is the number of Cowards
/// your opponents control."
#[test]
fn gornog_the_red_reaper_makes_cowards() {
    let s = attacking(&[GORNOG_THE_RED_REAPER, ELVISH_WARRIOR, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, GLORY_SEEKER])
        .build();
    let gornog = bf(&s, P0, &GORNOG_THE_RED_REAPER);
    let elf = bf(&s, P0, &ELVISH_WARRIOR);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let seeker = bf(&s, P1, &GLORY_SEEKER);
    assert!(attack(&s, P0, &[bears], P1).pending.is_none());
    let s = attack(&s, P0, &[gornog, elf, bears], P1);
    let own = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(bears)],
    };
    assert!(apply(&s, own, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert!(s.stack.is_empty(), "once for both Warriors");
    let is = |t: &str| s.characteristics(giant).unwrap().has_subtype(t);
    assert!(is("Coward") && !is("Giant"));
    assert_eq!(pt(&s, gornog), (3, 3));
    assert_eq!(pt(&s, elf), (3, 3));
    assert_eq!(pt(&s, bears), (2, 2));
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(giant, gornog)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(giant, bears)]).is_ok());
    assert!(try_declare_blocks(&s, P1, &[(seeker, gornog)]).is_ok());
    // No duration (its ruling).
    let s = Scenario::new()
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .add_to(&s);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert!(s.characteristics(giant).unwrap().has_subtype("Coward"));
    assert_eq!(pt(&s, gornog), (2, 3), "only while attacking");
}

/// Life of the Party: the opponent's copy is a token goaded for good, whose
/// own entering makes no more.
#[test]
fn life_of_the_party_throws_one_for_the_opponent() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[LIFE_OF_THE_PARTY])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let s = resolve_top(&play(&s, P0, &LIFE_OF_THE_PARTY, vec![]));
    assert!(s.stack.is_empty() && s.pending.is_none());
    let party = bf(&s, P0, &LIFE_OF_THE_PARTY);
    let swung = resolve_top(&attack(&to_declare_attackers(&s), P0, &[party], P1));
    assert_eq!(pt(&swung, party), (2, 1));
    let mut s = s;
    for turn in [2, 4] {
        s = advance_until(&s, |s| {
            s.turn.number == turn && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        assert!(try_declare_attack(&s, P1, &[], P0).is_err(), "goaded");
        let token = s.permanents_controlled_by(P1);
        assert_eq!(token.len(), 1);
        s = attack(&s, P1, &token, P0);
    }
}

/// P0's next upkeep, with `court`'s trigger waiting (for its targets, if it
/// has any).
fn to_upkeep(s: Scenario) -> GameState {
    let s = s
        .turn(2)
        .active_player(P1)
        .unknown_library(P0, 8)
        .unknown_library(P1, 8)
        .build();
    advance_until(&s, |s| {
        s.turn.active_player == P0 && (s.pending.is_some() || !s.stack.is_empty())
    })
}

/// Court of Embereth: "At the beginning of your upkeep, create a 3/1 red
/// Knight creature token. Then if you're the monarch, this enchantment deals X
/// damage to each opponent, where X is the number of creatures you control."
#[test]
fn court_of_embereth_makes_a_knight_and_counts_it() {
    let after = |monarch: PlayerId| {
        resolve_top(&to_upkeep(
            Scenario::new()
                .monarch(monarch)
                .battlefield(P0, &[COURT_OF_EMBERETH, GRIZZLY_BEARS])
                .battlefield(P1, &[GRIZZLY_BEARS]),
        ))
    };
    let s = after(P1);
    let knight = s.find_on_battlefield_named(P0, "Knight Token").unwrap();
    assert_eq!(pt(&s, knight), (3, 1));
    let knight = s.characteristics(knight).unwrap();
    assert_eq!(knight.colors, vec![Color::Red]);
    assert!(knight.has_subtype("Knight"));
    assert_eq!(s.player(P1).life, 20);
    let s = after(P0);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn crimson_fleet_commodore_crowns_its_controller() {
    let s = Scenario::new()
        .hand(P0, &[CRIMSON_FLEET_COMMODORE])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&play(&s, P0, &CRIMSON_FLEET_COMMODORE, vec![]));
    assert_eq!(s.monarch, Some(P0));
    assert!(s.has_keyword(bf(&s, P0, &CRIMSON_FLEET_COMMODORE), Keyword::Trample));
}
