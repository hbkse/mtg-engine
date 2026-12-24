//! Foundations Jumpstart (J25): black cards.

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

/// A payment from the pool that also sacrifices these permanents.
fn sacrificing_all(ids: &[ObjectId]) -> Payment {
    Payment {
        additional: ids
            .iter()
            .map(|id| AdditionalCost::Sacrifice(*id))
            .collect(),
        ..Payment::from_pool()
    }
}

fn token(id: &OracleId) -> CardDefinition {
    cards::token(id).unwrap()
}

// ----- Ruthless Technomancer ---------------------------------------------------------------

#[test]
fn ruthless_technomancer_turns_a_creature_into_treasures() {
    let s = Scenario::new()
        .hand(P0, &[RUTHLESS_TECHNOMANCER])
        .battlefield(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&play(&s, P0, &RUTHLESS_TECHNOMANCER, vec![]));
    let declined = choose(&s, P0, vec![]);
    assert_eq!(count_named(&declined, P0, "Treasure Token"), 0);
    let itself = bf(&s, P0, &RUTHLESS_TECHNOMANCER);
    let answer = |id| GameAction::ChooseObjects {
        player: P0,
        objects: vec![id],
    };
    for wrong in [itself, bf(&s, P1, &SERRA_ANGEL)] {
        assert!(apply(&s, answer(wrong), &ApplyFlags::NONE).is_err());
    }
    let s = act(&s, answer(bf(&s, P0, &HILL_GIANT)));
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_none());
    assert_eq!(count_named(&s, P0, "Treasure Token"), 3);
}

/// X is the artifacts sacrificed, at least one, and bounds the target's power.
#[test]
fn ruthless_technomancer_reanimates_by_power() {
    let s = Scenario::new()
        .battlefield(P0, &[RUTHLESS_TECHNOMANCER, SOL_RING])
        .permanent(P0, token(&cards::token_ids::TREASURE))
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT, ORNITHOPTER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let technomancer = bf(&s, P0, &RUTHLESS_TECHNOMANCER);
    let i = ability_index(&s, technomancer, "Sacrifice X artifacts");
    let ring = bf(&s, P0, &SOL_RING);
    let treasure = s
        .permanents()
        .find(|o| o.card.name == "Treasure Token")
        .unwrap()
        .id;
    let card = |c: &OracleId| s.find_in_graveyard(P0, c).unwrap();
    let with = |target, artifacts: &[ObjectId]| {
        activate_x(
            &s,
            P0,
            technomancer,
            i,
            vec![obj(target)],
            sacrificing_all(artifacts),
            artifacts.len() as u32,
        )
    };
    assert!(with(card(&ORNITHOPTER), &[]).is_err(), "X can't be 0");
    assert!(with(card(&GRIZZLY_BEARS), &[ring]).is_err());
    assert!(with(card(&HILL_GIANT), &[ring, treasure]).is_err());
    let s = resolve_top(&with(card(&GRIZZLY_BEARS), &[ring, treasure]).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_none());
}

fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .map_or(0, |o| o.counter(&CounterKind::PlusOnePlusOne))
}

/// Casts the card from the pool; it's left on the stack.
fn cast_pool(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    cast(s, P0, card, targets, Payment::from_pool())
}

fn paid(s: &GameState) -> GameState {
    pay(s, P0, Some(Payment::from_pool()))
}

// ----- Evereth, Viceroy of Plunder -----------------------------------------------

/// "Sacrifice another creature or artifact: Put a +1/+1 counter on Evereth.
/// If the sacrificed permanent was a Treasure, Evereth gains lifelink until
/// end of turn. Activate only as a sorcery."
#[test]
fn evereth_viceroy_of_plunder_gains_lifelink_from_a_treasure_only() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[EVERETH_VICEROY_OF_PLUNDER, GRIZZLY_BEARS, SOL_RING])
            .permanent(P0, cards::token(&cards::token_ids::TREASURE).unwrap())
            .battlefield(P1, &[GOBLIN_PIKER]),
        P0,
    )
    .build();
    let evereth = bf(&s, P0, &EVERETH_VICEROY_OF_PLUNDER);
    let feed = |s: &GameState, what: ObjectId| {
        activate(
            s,
            P0,
            evereth,
            ability_index(s, evereth, "Sacrifice another"),
            vec![],
            sacrificing(what),
        )
    };
    assert!(feed(&s, evereth).is_err(), "another creature");
    assert!(
        feed(&s, bf(&s, P1, &GOBLIN_PIKER)).is_err(),
        "one you control"
    );
    let fed = resolve_top(&feed(&s, bf(&s, P0, &GRIZZLY_BEARS)).unwrap());
    assert_eq!(pt(&fed, evereth), (3, 3));
    assert!(!fed.has_keyword(evereth, Keyword::Lifelink));
    let fed = resolve_top(&feed(&fed, bf(&fed, P0, &SOL_RING)).unwrap());
    assert!(!fed.has_keyword(evereth, Keyword::Lifelink));
    let treasure = tokens_named(&fed, P0, "Treasure Token")[0];
    let on_the_stack = feed(&fed, treasure).unwrap();
    let fed = resolve_top(&on_the_stack);
    assert_eq!(pt(&fed, evereth), (5, 5));
    assert!(fed.has_keyword(evereth, Keyword::Lifelink));

    // Only as a sorcery.
    let combat = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    assert!(feed(&combat, bf(&combat, P0, &GRIZZLY_BEARS)).is_err());
}

/// "When Evereth dies, you may pay {1}{B/R}. When you do, Evereth deals
/// damage equal to its power to each opponent." Its power as it last existed
/// on the battlefield (its ruling).
#[test]
fn evereth_viceroy_of_plunder_strikes_with_its_last_power() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[EVERETH_VICEROY_OF_PLUNDER])
            .counters(
                P0,
                &EVERETH_VICEROY_OF_PLUNDER,
                CounterKind::PlusOnePlusOne,
                2,
            )
            .hand(P0, &[MURDER]),
        P0,
    )
    .build();
    let evereth = bf(&s, P0, &EVERETH_VICEROY_OF_PLUNDER);
    let s = resolve_top(&cast_pool(&s, &MURDER, vec![Target::Object(evereth)]));
    let s = resolve_top(&s);
    let declined = pay(&s, P0, None);
    assert!(declined.stack.is_empty());
    assert_eq!(declined.player(P1).life, 20);
    let s = resolve_top(&paid(&s));
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(s.player(P0).life, 20);
}

// ----- Ozox, the Clattering King -------------------------------------------------

/// "When Ozox dies, create Jumblebones, a legendary 2/1 black Skeleton
/// creature token with "Jumblebones can't block" and "When Jumblebones
/// leaves the battlefield, return target card named Ozox, the Clattering King
/// from your graveyard to your hand.""
#[test]
fn ozox_the_clattering_king_comes_back_through_jumblebones() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[OZOX_THE_CLATTERING_KING])
            .graveyard(P0, &[GRIZZLY_BEARS])
            .graveyard(P1, &[OZOX_THE_CLATTERING_KING])
            .hand(P0, &[MURDER, UNSUMMON]),
        P0,
    )
    .build();
    let ozox = bf(&s, P0, &OZOX_THE_CLATTERING_KING);
    let s = resolve_top(&cast_pool(&s, &MURDER, vec![Target::Object(ozox)]));
    let s = resolve_top(&s);
    let bones = tokens_named(&s, P0, "Jumblebones");
    assert_eq!(bones.len(), 1);
    let bones = bones[0];
    assert_eq!(pt(&s, bones), (2, 1));
    let token = s.object(bones).unwrap();
    assert!(token.card.supertypes.contains(&Supertype::Legendary));

    // It leaves the battlefield without dying.
    let s = resolve_top(&cast_pool(&s, &UNSUMMON, vec![Target::Object(bones)]));
    let mine = s.find_in_graveyard(P0, &OZOX_THE_CLATTERING_KING).unwrap();
    // The only legal target: your own Ozox.
    let theirs = s.find_in_graveyard(P1, &OZOX_THE_CLATTERING_KING).unwrap();
    if let Some(Decision::TriggerTargets { .. }) = s.pending {
        let wrong = GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(theirs)],
        };
        assert!(apply(&s, wrong, &ApplyFlags::NONE).is_err());
    }
    let s = match s.pending {
        Some(_) => choose_targets(&s, P0, vec![Target::Object(mine)]),
        None => s,
    };
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &OZOX_THE_CLATTERING_KING).is_some());
}

/// "Ozox can't block.", and neither can Jumblebones.
#[test]
fn ozox_the_clattering_king_and_jumblebones_cant_block() {
    let s = plenty(
        Scenario::new()
            .active_player(P1)
            .battlefield(P1, &[GRIZZLY_BEARS])
            .battlefield(P0, &[OZOX_THE_CLATTERING_KING, OZOX_THE_CLATTERING_KING])
            .unknown_library(P1, 3),
        P0,
    )
    .build();
    // The legend rule (704.5j) leaves one, the other died.
    let s = act(&s, GameAction::pass(P1));
    let both = s.permanents_controlled_by(P0);
    let s = choose(&s, P0, vec![both[0]]);
    let s = resolve_top(&s);
    let bones = tokens_named(&s, P0, "Jumblebones")[0];
    let ozox = bf(&s, P0, &OZOX_THE_CLATTERING_KING);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = attack(&s, P1, &[bears], P0);
    let blocks = advance_until(&s, |s| {
        s.turn.step != Step::DeclareAttackers || s.pending.is_some()
    });
    for blocker in [bones, ozox] {
        assert!(try_declare_blocks(&blocks, P0, &[(blocker, bears)]).is_err());
    }
}

// ----- Revoke Demise -------------------------------------------------------------

/// "This spell costs {2} less to cast if it targets a creature card with mana
/// value 3 or less. Return target creature card from your graveyard to the
/// battlefield. You gain 2 life."
#[test]
fn revoke_demise_is_cheaper_for_a_small_creature() {
    let s = Scenario::new()
        .hand(P0, &[REVOKE_DEMISE])
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT, DIVINATION])
        .graveyard(P1, &[GOBLIN_PIKER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let card = |p, id: &OracleId| Target::Object(s.find_in_graveyard(p, id).unwrap());
    let cast_on = |t| try_cast(&s, P0, &REVOKE_DEMISE, vec![t], Payment::from_pool());
    assert!(cast_on(card(P0, &HILL_GIANT)).is_err(), "mana value 4");
    assert!(cast_on(card(P0, &DIVINATION)).is_err(), "no creature card");
    assert!(cast_on(card(P1, &GOBLIN_PIKER)).is_err(), "not yours");
    let s = resolve_top(&cast_on(card(P0, &GRIZZLY_BEARS)).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).life, 22);
}

// ----- Scourge of the Undercity --------------------------------------------------

/// "When this creature enters, another target creature you control gains
/// lifelink until end of turn."
#[test]
fn scourge_of_the_undercity_shares_lifelink() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[GOBLIN_PIKER])
            .hand(P0, &[SCOURGE_OF_THE_UNDERCITY]),
        P0,
    )
    .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = play(&s, P0, &SCOURGE_OF_THE_UNDERCITY, vec![]);
    let s = match s.pending {
        Some(_) => choose_targets(&s, P0, vec![Target::Object(bears)]),
        None => s,
    };
    let s = resolve_top(&s);
    assert!(s.has_keyword(bears, Keyword::Lifelink));
}

// ----- Wriggling Grub ------------------------------------------------------------

/// "When this creature dies, create two 1/1 black and green Worm creature
/// tokens."
#[test]
fn wriggling_grub_leaves_two_worms() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[WRIGGLING_GRUB])
            .hand(P0, &[SHOCK]),
        P0,
    )
    .build();
    let grub = bf(&s, P0, &WRIGGLING_GRUB);
    let s = resolve_top(&cast_pool(&s, &SHOCK, vec![Target::Object(grub)]));
    let s = resolve_top(&s);
    let worms = tokens_named(&s, P0, "Worm Token");
    assert_eq!(worms.len(), 2);
    assert_eq!(pt(&s, worms[0]), (1, 1));
}

/// The counters of Evereth's tests are +1/+1 counters.
#[test]
fn evereth_viceroy_of_plunder_counts_its_counters() {
    let s = plenty(
        Scenario::new().battlefield(P0, &[EVERETH_VICEROY_OF_PLUNDER, SOL_RING]),
        P0,
    )
    .build();
    let evereth = bf(&s, P0, &EVERETH_VICEROY_OF_PLUNDER);
    let i = ability_index(&s, evereth, "Sacrifice another");
    let ring = bf(&s, P0, &SOL_RING);
    let s = resolve_top(&activate(&s, P0, evereth, i, vec![], sacrificing(ring)).unwrap());
    assert_eq!(plus_counters(&s, evereth), 1);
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

// ----- Aphelia, Viper Whisperer --------------------------------------------------

/// "Whenever Aphelia attacks, you may pay {1}{B/G}. If you do, create a 1/1
/// black Snake creature token with deathtouch."
#[test]
fn aphelia_viper_whisperer_calls_a_snake() {
    let s = attacking(&[APHELIA_VIPER_WHISPERER]).build();
    let aphelia = bf(&s, P0, &APHELIA_VIPER_WHISPERER);
    let s = resolve_top(&attack(&s, P0, &[aphelia], P1));
    assert!(tokens_named(&pay(&s, P0, None), P0, "Snake Token").is_empty());
    let s = paid(&s);
    let snakes = tokens_named(&s, P0, "Snake Token");
    assert_eq!(snakes.len(), 1);
    assert_eq!(pt(&s, snakes[0]), (1, 1));
    assert!(s.has_keyword(snakes[0], Keyword::Deathtouch));
}

/// "{4}{B}: Until end of turn, whenever one or more Gorgons and/or Snakes you
/// control deal combat damage to a player, that player loses half their life,
/// rounded up.": once for all of them, after the damage (its ruling).
#[test]
fn aphelia_viper_whisperer_halves_a_life_total() {
    let hit = |attackers: &[OracleId], active: bool| {
        let s = attacking(attackers)
            .battlefield(P0, &[APHELIA_VIPER_WHISPERER])
            .life(P1, 12)
            .build();
        let s = if active {
            let ability = "Until end of turn";
            let aphelia = bf(&s, P0, &APHELIA_VIPER_WHISPERER);
            let with: Vec<ObjectId> = attackers.iter().map(|c| bf(&s, P0, c)).collect();
            assert!(!with.contains(&aphelia));
            let s = attack(&s, P0, &with, P1);
            resolve_top(&use_ability(&s, P0, &APHELIA_VIPER_WHISPERER, ability, vec![]).unwrap())
        } else {
            let with: Vec<ObjectId> = attackers.iter().map(|c| bf(&s, P0, c)).collect();
            attack(&s, P0, &with, P1)
        };
        advance_until(&s, |s| s.turn.step == Step::EndOfCombat)
            .player(P1)
            .life
    };
    // Two damage each from a Gorgon and a Snake: 12, 8, then 4.
    let two = [SCOURGE_OF_THE_UNDERCITY, WATCHFUL_NAGA];
    assert_eq!(hit(&two, false), 8);
    assert_eq!(hit(&two, true), 4);
    // 12 - 3 = 9: half of it, rounded up, is 5.
    assert_eq!(hit(&[AMBUSH_VIPER, LLANOWAR_ELVES], true), 12 - 3 - 5);
    assert_eq!(hit(&[GRIZZLY_BEARS], true), 10);
}

// ----- Fumulus, the Infestation --------------------------------------------------

/// "Whenever a player sacrifices a nontoken creature, create a 1/1 black
/// Insect creature token with flying.": an opponent's too, and Fumulus itself
/// (its ruling), not a token, nor a noncreature.
#[test]
fn fumulus_the_infestation_breeds_on_every_sacrifice() {
    let s = plenty(
        Scenario::new().battlefield(
            P0,
            &[
                FUMULUS_THE_INFESTATION,
                GRIZZLY_BEARS,
                SOL_RING,
                BARTOLOME_DEL_PRESIDIO,
            ],
        ),
        P0,
    )
    .build();
    let outlet = bf(&s, P0, &BARTOLOME_DEL_PRESIDIO);
    let feed = |s: &GameState, what| {
        let i = ability_index(s, outlet, "Sacrifice another");
        activate(s, P0, outlet, i, vec![], sacrificing(what)).unwrap()
    };
    // The outlet's ability waits under the trigger.
    let after = feed(&s, bf(&s, P0, &GRIZZLY_BEARS));
    assert_eq!(after.stack.len(), 2);
    let after = resolve_top(&after);
    let insects = tokens_named(&after, P0, "Insect Token");
    assert_eq!(insects.len(), 1);
    assert_eq!(pt(&after, insects[0]), (1, 1));
    assert!(after.has_keyword(insects[0], Keyword::Flying));
    let after = resolve_top(&after);
    assert_eq!(feed(&after, insects[0]).stack.len(), 1, "a token");
    assert_eq!(feed(&s, bf(&s, P0, &SOL_RING)).stack.len(), 1);
    let itself = feed(&s, bf(&s, P0, &FUMULUS_THE_INFESTATION));
    assert_eq!(itself.stack.len(), 2);

    let s = plenty(
        Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[FUMULUS_THE_INFESTATION])
            .battlefield(P1, &[GRIZZLY_BEARS, BARTOLOME_DEL_PRESIDIO]),
        P1,
    )
    .build();
    let theirs = bf(&s, P1, &BARTOLOME_DEL_PRESIDIO);
    let i = ability_index(&s, theirs, "Sacrifice another");
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = activate(&s, P1, theirs, i, vec![], sacrificing(bears)).unwrap();
    let s = resolve_top(&s);
    assert_eq!(tokens_named(&s, P0, "Insect Token").len(), 1);
}

/// "Whenever an Insect, Leech, Slug, or Worm you control attacks, defending
/// player loses 1 life and you gain 1 life."
#[test]
fn fumulus_the_infestation_drains_for_each_crawler() {
    let s = attacking(&[FUMULUS_THE_INFESTATION, WRIGGLING_GRUB, GRIZZLY_BEARS]).build();
    let ids = [&FUMULUS_THE_INFESTATION, &WRIGGLING_GRUB, &GRIZZLY_BEARS].map(|c| bf(&s, P0, c));
    let s = attack(&s, P0, &ids, P1);
    assert_eq!(s.stack.len(), 2, "not the Bear");
    let s = resolve_top(&resolve_top(&s));
    assert_eq!((s.player(P0).life, s.player(P1).life), (22, 18));
}

// ----- Nazar, the Velvet Fang ----------------------------------------------------

fn feeding() -> CounterKind {
    CounterKind::Named("feeding".into())
}

/// "Whenever you gain life, put a feeding counter on Nazar.": one for each
/// life gain, however much (its rulings), and none for an opponent's.
#[test]
fn nazar_the_velvet_fang_feeds_once_for_each_life_gain() {
    let s = plenty(
        plenty(
            Scenario::new()
                .battlefield(P0, &[NAZAR_THE_VELVET_FANG])
                .hand(P0, &[ANGELS_MERCY])
                .hand(P1, &[ANGELS_MERCY]),
            P0,
        ),
        P1,
    )
    .build();
    let nazar = bf(&s, P0, &NAZAR_THE_VELVET_FANG);
    let s = resolve_top(&resolve_top(&cast_pool(&s, &ANGELS_MERCY, vec![])));
    assert_eq!(s.player(P0).life, 27);
    assert_eq!(s.object(nazar).unwrap().counter(&feeding()), 1);
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(&s, P1, &ANGELS_MERCY, vec![], Payment::from_pool()));
    assert_eq!(s.player(P1).life, 27);
    assert!(s.stack.is_empty());
}

/// "Whenever Nazar attacks, you may remove three feeding counters from it.
/// If you do, you draw three cards and you lose 3 life."
#[test]
fn nazar_the_velvet_fang_trades_three_counters_for_three_cards() {
    let attack_with = |n: u32| {
        let s = attacking(&[NAZAR_THE_VELVET_FANG])
            .counters(P0, &NAZAR_THE_VELVET_FANG, feeding(), n)
            .build();
        let nazar = bf(&s, P0, &NAZAR_THE_VELVET_FANG);
        (resolve_top(&attack(&s, P0, &[nazar], P1)), nazar)
    };
    // Two counters aren't enough: nothing is asked.
    let (s, nazar) = attack_with(2);
    assert!(s.pending.is_none());
    assert_eq!(s.object(nazar).unwrap().counter(&feeding()), 2);
    assert_eq!(s.player(P0).life, 20);

    let (s, nazar) = attack_with(4);
    let no = option(&s, P0, 0);
    assert_eq!(no.object(nazar).unwrap().counter(&feeding()), 4);
    assert_eq!(no.player(P0).hand.len(), 0);
    let yes = option(&s, P0, 1);
    assert_eq!(yes.object(nazar).unwrap().counter(&feeding()), 1);
    assert_eq!(yes.player(P0).hand.len(), 3);
    assert_eq!(yes.player(P0).life, 17);
}

/// Gone before the ability resolves, Nazar has no counters to remove: no
/// cards, no life lost (its ruling).
#[test]
fn nazar_the_velvet_fang_must_still_be_there() {
    let s = attacking(&[NAZAR_THE_VELVET_FANG])
        .counters(P0, &NAZAR_THE_VELVET_FANG, feeding(), 3)
        .hand(P0, &[MURDER])
        .build();
    let nazar = bf(&s, P0, &NAZAR_THE_VELVET_FANG);
    let s = attack(&s, P0, &[nazar], P1);
    let s = resolve_top(&cast_pool(&s, &MURDER, vec![Target::Object(nazar)]));
    let s = resolve_top(&s);
    assert!(s.pending.is_none() && s.stack.is_empty());
    assert_eq!(s.player(P0).life, 20);
    assert!(s.player(P0).hand.is_empty());
}
