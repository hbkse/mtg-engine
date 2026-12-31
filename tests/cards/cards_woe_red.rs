//! Behaviour tests for the red Wilds of Eldraine (WOE) cards, each checked
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::queries;
use mtg_engine::*;

/// Torch the Tower, not bargained: "deals 2 damage to target creature or
/// planeswalker"; "If a permanent dealt damage by Torch the Tower would die
/// this turn, exile it instead."
#[test]
fn torch_the_tower_deals_two_and_exiles_what_dies() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[TORCH_THE_TOWER])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TORCH_THE_TOWER,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(
        s.player(P1).graveyard.is_empty(),
        "exiled, not put into the graveyard"
    );
    assert_eq!(s.exile.len(), 1);
    assert!(s.pending.is_none(), "no scry when not bargained");
}

/// Bargained (sacrificing an artifact): "instead it deals 3 damage to that
/// permanent and you scry 1"; the exile lasts the turn, so a creature it
/// damaged that dies later this turn is exiled too.
#[test]
fn torch_the_tower_bargained_deals_three_and_scries() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 3)
        .battlefield(P0, &[FOUNTAINPORT_BELL])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[TORCH_THE_TOWER, BOULDER_DASH])
        .library(P0, &[ISLAND])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bell = s.find_on_battlefield(P0, &FOUNTAINPORT_BELL).unwrap();
    let payment = Payment {
        additional: vec![
            AdditionalCost::OptionalCost,
            AdditionalCost::Sacrifice(bell),
        ],
        ..Payment::from_pool()
    };
    let s = cast(
        &s,
        P0,
        &TORCH_THE_TOWER,
        vec![Target::Object(angel)],
        payment,
    );
    assert!(
        s.find_on_battlefield(P0, &FOUNTAINPORT_BELL).is_none(),
        "sacrificed"
    );
    let s = keep_all(&resolve_top(&s));
    assert_eq!(s.object(angel).unwrap().damage, 3);
    let s = resolve_top(&cast(
        &s,
        P0,
        &BOULDER_DASH,
        vec![Target::Player(P1), Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s.player(P1).graveyard.is_empty(), "exiled instead of dying");
}

/// Torch the Tower can't target a player.
#[test]
fn torch_the_tower_targets_only_creatures_and_planeswalkers() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .hand(P0, &[TORCH_THE_TOWER])
        .build();
    assert!(
        try_cast(
            &s,
            P0,
            &TORCH_THE_TOWER,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Frantic Firebolt: "deals X damage to target creature, where X is 2 plus
/// the number of cards in your graveyard that are instant cards, sorcery
/// cards, and/or have an Adventure."
#[test]
fn frantic_firebolt_counts_instants_sorceries_and_adventurer_cards() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 3)
        .graveyard(
            P0,
            &[
                GLOIN_THE_MIGHTY_EASY_PICKINGS,
                LIGHTNING_BOLT,
                GRIZZLY_BEARS,
            ],
        )
        .graveyard(P1, &[LIGHTNING_BOLT])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[FRANTIC_FIREBOLT])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();

    let s = resolve_top(&cast(
        &s,
        P0,
        &FRANTIC_FIREBOLT,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));

    assert!(
        s.find_on_battlefield(P1, &SERRA_ANGEL).is_none(),
        "4 damage"
    );

    let s = Scenario::new()
        .mana(P0, ManaType::Red, 3)
        .graveyard(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[FRANTIC_FIREBOLT])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FRANTIC_FIREBOLT,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(angel).unwrap().damage, 2);
}

/// Monstrous Rage: "Target creature gets +2/+0 until end of turn. Create a
/// Monster Role token attached to it." A second one's Monster replaces the
/// first (704.5z: your newest Role on it stays).
#[test]
fn monstrous_rage_pumps_and_attaches_a_monster_role_replacing_your_older_role() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 2)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[MONSTROUS_RAGE, MONSTROUS_RAGE])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MONSTROUS_RAGE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let card = s.characteristics(bears).unwrap();
    assert_eq!((card.power, card.toughness), (Some(5), Some(3)));
    assert!(s.has_keyword(bears, Keyword::Trample));
    let first = s.find_on_battlefield_named(P0, "Monster").unwrap();
    assert_eq!(s.object(first).unwrap().attached_to, Some(bears));

    let s = resolve_top(&cast(
        &s,
        P0,
        &MONSTROUS_RAGE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));

    let monsters: Vec<_> = s
        .battlefield
        .iter()
        .filter(|id| s.object(**id).unwrap().card.name == "Monster")
        .collect();
    assert_eq!(monsters.len(), 1, "the older Monster Role is gone");
    assert_ne!(*monsters[0], first);
    let card = s.characteristics(bears).unwrap();
    assert_eq!((card.power, card.toughness), (Some(7), Some(3)));
}

/// Imodane, the Pyrohammer: "Whenever an instant or sorcery spell you
/// control that targets only a single creature deals damage to that
/// creature, Imodane deals that much damage to each opponent." A Bolt at
/// a player doesn't trigger it.
#[test]
fn imodane_the_pyrohammer_copies_burn_at_a_single_creature() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 2)
        .battlefield(P0, &[IMODANE_THE_PYROHAMMER])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "Imodane's trigger");
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);

    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty(), "the target is a player");
    assert_eq!(s.player(P1).life, 14);
}

// ----- Shared helpers ---------------------------------------------------------

fn permanents_named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

/// Bargain (702.166): sacrificing `permanent` as an optional additional cost.
fn bargain_with(permanent: ObjectId) -> Payment {
    Payment {
        additional: vec![
            AdditionalCost::OptionalCost,
            AdditionalCost::Sacrifice(permanent),
        ],
        ..Payment::from_pool()
    }
}

/// P0's turn: casts `n` Grizzly Bears (two permanents entering is a
/// celebration), each resolved, then runs to the beginning of combat, where
/// a trigger is waiting, or on to the declare attackers step when none is.
fn celebrate_then_combat(s: &GameState, bears: usize) -> GameState {
    let mut s = s.clone();
    for _ in 0..bears {
        s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    }
    advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && (s.pending.is_some() || !s.stack.is_empty())
            || s.turn.step == Step::DeclareAttackers
    })
}

fn can_block(s: &GameState, blocker: ObjectId, attacker: ObjectId) -> bool {
    apply(
        s,
        GameAction::declare_blockers(P1, vec![BlockDeclaration { blocker, attacker }]).build(),
        &ApplyFlags::NONE,
    )
    .is_ok()
}

fn is_refused_target(s: &GameState, target: ObjectId) -> bool {
    apply(
        s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(target)],
        },
        &ApplyFlags::NONE,
    )
    .is_err()
}

/// Belligerent of the Ball: "Celebration — At the beginning of combat on
/// your turn, if two or more nonland permanents entered the battlefield
/// under your control this turn, target creature you control gets +1/+0 and
/// gains menace until end of turn."
#[test]
fn belligerent_of_the_ball_pumps_and_gives_menace_when_celebrating() {
    let setup = || {
        Scenario::new()
            .mana(P0, ManaType::Green, 4)
            .battlefield(P0, &[BELLIGERENT_OF_THE_BALL])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
            .build()
    };
    let s = celebrate_then_combat(&setup(), 2);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    // Only a creature you control.
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(is_refused_target(&s, giant));
    let ogre = s.find_on_battlefield(P0, &BELLIGERENT_OF_THE_BALL).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(ogre)]);
    let s = resolve_top(&s);
    assert_eq!(s.power(ogre), Some(4));
    assert!(s.has_keyword(ogre, Keyword::Menace));

    // One permanent isn't a celebration.
    let s = celebrate_then_combat(&setup(), 1);
    assert_eq!(s.turn.step, Step::DeclareAttackers);
    let ogre = s.find_on_battlefield(P0, &BELLIGERENT_OF_THE_BALL).unwrap();
    assert_eq!(s.power(ogre), Some(3));
}

/// Beat a Path: "Up to two target creatures can't block this turn." Then
/// Bellowing Bruiser (4/4 haste) is cast from exile.
#[test]
fn beat_a_path_stops_two_creatures_blocking_and_the_bruiser_has_haste() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 8)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[BELLOWING_BRUISER_BEAT_A_PATH])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs: Vec<_> = permanents_named(&s, P1, "Grizzly Bears");
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let card = s.find_in_hand(P0, &BELLOWING_BRUISER_BEAT_A_PATH).unwrap();
    let s = resolve_top(
        &cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(theirs[0]), Target::Object(theirs[1])],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    // Cast the Bruiser from exile: it has haste.
    let bruiser = exiled(&s, &BELLOWING_BRUISER_BEAT_A_PATH);
    let s = resolve_top(&cast_from(&s, P0, bruiser, vec![], Payment::from_pool()).unwrap());
    let bruiser = s
        .find_on_battlefield(P0, &BELLOWING_BRUISER_BEAT_A_PATH)
        .unwrap();
    assert_eq!(s.power(bruiser), Some(4));
    assert!(s.has_keyword(bruiser, Keyword::Haste));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears, bruiser], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(!can_block(&s, theirs[0], bears));
    assert!(!can_block(&s, theirs[1], bears));
    assert!(
        can_block(&s, giant, bears),
        "only two creatures were chosen"
    );
}

/// Bespoke Battlegarb: "Equipped creature gets +2/+0. Celebration — At the
/// beginning of combat on your turn, if two or more nonland permanents
/// entered the battlefield under your control this turn, attach this
/// Equipment to up to one target creature you control."
#[test]
fn bespoke_battlegarb_attaches_itself_when_celebrating() {
    let setup = || {
        Scenario::new()
            .mana(P0, ManaType::Green, 6)
            .battlefield(P0, &[BESPOKE_BATTLEGARB, SERRA_ANGEL])
            .hand(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
            .build()
    };
    let s = celebrate_then_combat(&setup(), 2);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(angel)]);
    let s = resolve_top(&s);
    let garb = s.find_on_battlefield(P0, &BESPOKE_BATTLEGARB).unwrap();
    assert_eq!(s.object(garb).unwrap().attached_to, Some(angel));
    assert_eq!(s.power(angel), Some(6));

    // Declining the target ("up to one") attaches nothing.
    let s = celebrate_then_combat(&setup(), 2);
    let s = choose_targets(&s, P0, vec![Target::Unchosen]);
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    let garb = s.find_on_battlefield(P0, &BESPOKE_BATTLEGARB).unwrap();
    assert_eq!(s.object(garb).unwrap().attached_to, None);

    // No celebration, no trigger.
    let s = celebrate_then_combat(&setup(), 1);
    assert_eq!(s.turn.step, Step::DeclareAttackers);
}

/// Boundary Lands Ranger: "At the beginning of combat on your turn, if you
/// control a creature with power 4 or greater, you may discard a card. If
/// you do, draw a card."
#[test]
fn boundary_lands_ranger_loots_only_with_a_big_creature() {
    let setup = |big: bool| {
        let mine = if big { vec![SERRA_ANGEL] } else { vec![] };
        Scenario::new()
            .battlefield(P0, &[BOUNDARY_LANDS_RANGER])
            .battlefield(P0, &mine)
            .battlefield(P1, &[SERRA_ANGEL])
            .hand(P0, &[ISLAND])
            .library(P0, &[PLAINS, PLAINS])
            .build()
    };
    let at_combat = |s: &GameState| {
        advance_until(s, |s| {
            s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty()
        })
    };
    let s = resolve_top(&at_combat(&setup(true)));
    let Some(Decision::EffectChoice { .. }) = s.pending.clone() else {
        panic!("expected a discard choice, got {:?}", s.pending);
    };
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_in_hand(P0, &PLAINS).is_some(), "drew a card");
    assert_eq!(s.player(P0).graveyard.len(), 1);

    // Declined: nothing happens.
    let s = resolve_top(&at_combat(&setup(true)));
    let s = choose(&s, P0, vec![]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.player(P0).graveyard.is_empty());

    // The opponent's big creature doesn't count.
    let s = advance_until(&setup(false), |s| s.turn.step == Step::DeclareAttackers);
    assert!(s.stack.is_empty());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// Charming Scoundrel: "Haste. When this creature enters, choose one —
/// Discard a card, then draw a card; Create a Treasure token; Create a Wicked
/// Role token attached to target creature you control."
#[test]
fn charming_scoundrel_modes() {
    let setup = || {
        Scenario::new()
            .mana(P0, ManaType::Red, 2)
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[CHARMING_SCOUNDREL, ISLAND])
            .library(P0, &[PLAINS])
            .build()
    };
    let enter = |mode: usize| {
        let s = resolve_top(&cast(
            &setup(),
            P0,
            &CHARMING_SCOUNDREL,
            vec![],
            Payment::from_pool(),
        ));
        match &s.pending {
            Some(Decision::TriggerMode { .. }) => option(&s, P0, mode),
            other => panic!("expected a mode choice, got {other:?}"),
        }
    };
    // Loot: discard the Island, draw the Plains.
    // (The only card in hand is discarded without asking.)
    let s = resolve_top(&enter(0));
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_none());
    // Treasure.
    let s = resolve_top(&enter(1));
    assert_eq!(permanents_named(&s, P0, "Treasure Token").len(), 1);
    // Wicked Role on a creature you control (not an opponent's).
    let s = enter(2);
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(is_refused_target(&s, theirs));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    let role = s.find_on_battlefield_named(P0, "Wicked").unwrap();
    assert_eq!(s.object(role).unwrap().attached_to, Some(bears));
    assert_eq!(s.power(bears), Some(3));
}

/// Cut In: "deals 4 damage to target creature. Create a Young Hero Role
/// token attached to up to one target creature you control."
#[test]
fn cut_in_deals_four_and_gives_a_young_hero_role() {
    let setup = || {
        Scenario::new()
            .mana(P0, ManaType::Red, 4)
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[SERRA_ANGEL])
            .hand(P0, &[CUT_IN])
            .build()
    };
    let s = setup();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let done = resolve_top(&cast(
        &s,
        P0,
        &CUT_IN,
        vec![Target::Object(angel), Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(done.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    let role = done.find_on_battlefield_named(P0, "Young Hero").unwrap();
    assert_eq!(done.object(role).unwrap().attached_to, Some(bears));
    // The Role's target must be a creature you control.
    assert!(
        try_cast(
            &s,
            P0,
            &CUT_IN,
            vec![Target::Object(angel), Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err()
    );
    // "Up to one": the Role is optional.
    let done = resolve_top(&cast(
        &s,
        P0,
        &CUT_IN,
        vec![Target::Object(angel), Target::Unchosen],
        Payment::from_pool(),
    ));
    assert!(done.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(done.find_on_battlefield_named(P0, "Young Hero").is_none());
}

/// Edgewall Pack: "Menace. When this creature enters, create a 1/1 black Rat
/// creature token with 'This token can't block.'"
#[test]
fn edgewall_pack_makes_a_rat() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 4)
        .hand(P0, &[EDGEWALL_PACK])
        .build();
    let s = resolve_top(&cast(&s, P0, &EDGEWALL_PACK, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let pack = s.find_on_battlefield(P0, &EDGEWALL_PACK).unwrap();
    assert!(s.has_keyword(pack, Keyword::Menace));
    let rats = permanents_named(&s, P0, "Rat Token");
    assert_eq!(rats.len(), 1);
    assert_eq!((s.power(rats[0]), s.toughness(rats[0])), (Some(1), Some(1)));
}

/// Embereth Veteran: "{1}, Sacrifice this creature: Create a Young Hero Role
/// token attached to another target creature." An opponent's creature is
/// fine; the Veteran itself isn't.
#[test]
fn embereth_veteran_sacrifices_for_a_young_hero_role() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .battlefield(P0, &[EMBERETH_VETERAN])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let vet = s.find_on_battlefield(P0, &EMBERETH_VETERAN).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, vet, "Young Hero");
    assert!(
        activate(
            &s,
            P0,
            vet,
            index,
            vec![Target::Object(vet)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            vet,
            index,
            vec![Target::Object(theirs)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &EMBERETH_VETERAN).is_none());
    let role = s.find_on_battlefield_named(P0, "Young Hero").unwrap();
    assert_eq!(s.object(role).unwrap().attached_to, Some(theirs));
    assert_eq!(s.object(role).unwrap().controller, P0);
}

/// Flick a Coin: "deals 1 damage to any target. You create a Treasure token.
/// Draw a card."
#[test]
fn flick_a_coin_pings_makes_a_treasure_and_draws() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 3)
        .hand(P0, &[FLICK_A_COIN])
        .library(P0, &[PLAINS])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FLICK_A_COIN,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(permanents_named(&s, P0, "Treasure Token").len(), 1);
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
}

/// Food Fight: "Artifacts you control have '{2}, Sacrifice this artifact: It
/// deals damage to any target equal to 1 plus the number of permanents named
/// Food Fight you control.'"
#[test]
fn food_fight_gives_artifacts_a_sacrifice_ping() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 2)
        .battlefield(P0, &[FOOD_FIGHT, FOOD_FIGHT, FOUNTAINPORT_BELL])
        .battlefield(P1, &[FOUNTAINPORT_BELL])
        .build();
    let bell = s.find_on_battlefield(P0, &FOUNTAINPORT_BELL).unwrap();
    let theirs = s.find_on_battlefield(P1, &FOUNTAINPORT_BELL).unwrap();
    // An opponent's artifact doesn't get it.
    assert!(!s.abilities_of(theirs).iter().any(|a| matches!(
        a,
        Ability::Activated(a) if a.text.as_deref().is_some_and(|t| t.contains("Food Fight"))
    )));
    let index = ability_index(&s, bell, "Food Fight");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            bell,
            index,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &FOUNTAINPORT_BELL).is_none());
    assert_eq!(s.player(P1).life, 17, "1 plus two Food Fights");
}

/// Gnawing Crescendo: "Creatures you control get +2/+0 until end of turn.
/// Whenever a nontoken creature you control dies this turn, create a 1/1
/// black Rat creature token with 'This token can't block.'"
#[test]
fn gnawing_crescendo_pumps_and_makes_rats_for_nontoken_deaths() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 4)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .hand(P0, &[GNAWING_CRESCENDO, SHOCK])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GNAWING_CRESCENDO,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(4));
    assert_eq!(s.power(giant), Some(3), "only your creatures");
    // An opponent's creature dying makes nothing.
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(theirs)],
        Payment::from_pool(),
    ));
    assert!(permanents_named(&s, P0, "Rat Token").is_empty());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Gnawing Crescendo: your own nontoken creature dying makes a Rat; the Rat
/// (a token) makes no more.
#[test]
fn gnawing_crescendo_makes_a_rat_when_your_creature_dies() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 5)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[GNAWING_CRESCENDO, SHOCK, SHOCK])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GNAWING_CRESCENDO,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    let rats = permanents_named(&s, P0, "Rat Token");
    assert_eq!(rats.len(), 1);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(rats[0])],
        Payment::from_pool(),
    ));
    assert!(
        permanents_named(&s, P0, "Rat Token").is_empty(),
        "no Rat for a token"
    );
}

/// Goddric, Cloaked Reveler: "Haste. Celebration — As long as two or more
/// nonland permanents entered the battlefield under your control this turn,
/// Goddric is a Dragon with base power and toughness 4/4, flying, and '{R}:
/// Dragons you control get +1/+0 until end of turn.'"
#[test]
fn goddric_becomes_a_dragon_when_celebrating() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 4)
        .mana(P0, ManaType::Red, 4)
        .battlefield(P0, &[GODDRIC_CLOAKED_REVELER])
        .hand(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .build();
    let goddric = s.find_on_battlefield(P0, &GODDRIC_CLOAKED_REVELER).unwrap();
    assert!(s.has_keyword(goddric, Keyword::Haste));
    assert!(!s.has_keyword(goddric, Keyword::Flying));
    assert_eq!(s.power(goddric), Some(3));
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(s.power(goddric), Some(4));
    assert_eq!(s.toughness(goddric), Some(4));
    assert!(s.has_keyword(goddric, Keyword::Flying));
    assert!(s.has_keyword(goddric, Keyword::Haste));
    let chars = s.characteristics(goddric).unwrap();
    assert!(chars.has_subtype("Dragon"));
    assert!(
        !chars.has_subtype("Human"),
        "he loses his other creature types"
    );
    // "{R}: Dragons you control get +1/+0."
    let index = ability_index(&s, goddric, "Dragons you control");
    let s = resolve_top(&activate(&s, P0, goddric, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(goddric), Some(5));
}

fn rat_token() -> CardDefinition {
    cards::token(&cards::token_ids::RAT_1_1_BLACK_THIS_TOKEN_CANT_BLOCK).unwrap()
}

/// Grabby Giant: "Reach. {2}{R}, Sacrifice an artifact or land: Draw a
/// card." That's Mine: "Create a Treasure token."
#[test]
fn grabby_giant_sacrifices_an_artifact_or_land_to_draw() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 3)
        .battlefield(
            P0,
            &[GRABBY_GIANT_THATS_MINE, FOUNTAINPORT_BELL, GRIZZLY_BEARS],
        )
        .library(P0, &[PLAINS])
        .build();
    let giant = s.find_on_battlefield(P0, &GRABBY_GIANT_THATS_MINE).unwrap();
    assert!(s.has_keyword(giant, Keyword::Reach));
    let bell = s.find_on_battlefield(P0, &FOUNTAINPORT_BELL).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, giant, "Sacrifice an artifact or land");
    let pay_with = |id| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    };
    // A creature that is neither can't be sacrificed.
    assert!(activate(&s, P0, giant, index, vec![], pay_with(bears)).is_err());
    let s = resolve_top(&activate(&s, P0, giant, index, vec![], pay_with(bell)).unwrap());
    assert!(s.find_on_battlefield(P0, &FOUNTAINPORT_BELL).is_none());
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
}

#[test]
fn thats_mine_makes_a_treasure_then_the_giant_is_cast_from_exile() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 6)
        .hand(P0, &[GRABBY_GIANT_THATS_MINE])
        .build();
    let card = s.find_in_hand(P0, &GRABBY_GIANT_THATS_MINE).unwrap();
    let s = resolve_top(&cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert_eq!(permanents_named(&s, P0, "Treasure Token").len(), 1);
    let giant = exiled(&s, &GRABBY_GIANT_THATS_MINE);
    let s = resolve_top(&cast_from(&s, P0, giant, vec![], Payment::from_pool()).unwrap());
    let giant = s.find_on_battlefield(P0, &GRABBY_GIANT_THATS_MINE).unwrap();
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(4), Some(3)));
}

/// Grand Ball Guest: "Celebration — This creature gets +1/+1 and has trample
/// as long as two or more nonland permanents entered the battlefield under
/// your control this turn."
#[test]
fn grand_ball_guest_grows_and_tramples_when_celebrating() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 4)
        .battlefield(P0, &[GRAND_BALL_GUEST])
        .hand(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .build();
    let guest = s.find_on_battlefield(P0, &GRAND_BALL_GUEST).unwrap();
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(s.power(guest), Some(2));
    assert!(!s.has_keyword(guest, Keyword::Trample));
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!((s.power(guest), s.toughness(guest)), (Some(3), Some(3)));
    assert!(s.has_keyword(guest, Keyword::Trample));
}

/// Harried Spearguard: "Haste. When this creature dies, create a 1/1 black
/// Rat creature token with 'This token can't block.'"
#[test]
fn harried_spearguard_leaves_a_rat_when_it_dies() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .battlefield(P0, &[HARRIED_SPEARGUARD])
        .hand(P0, &[SHOCK])
        .build();
    let guard = s.find_on_battlefield(P0, &HARRIED_SPEARGUARD).unwrap();
    assert!(s.has_keyword(guard, Keyword::Haste));
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(guard)],
        Payment::from_pool(),
    ));
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    assert!(s.find_on_battlefield(P0, &HARRIED_SPEARGUARD).is_none());
    assert_eq!(permanents_named(&s, P0, "Rat Token").len(), 1);
}

/// Hearth Elemental: "This spell costs {X} less to cast, where X is the
/// number of cards in your graveyard that are instant cards, sorcery cards,
/// and/or have an Adventure." Stoke Genius: "Discard your hand, then draw two
/// cards."
#[test]
fn hearth_elemental_costs_less_for_instants_sorceries_and_adventurers() {
    let setup = |graveyard: &[OracleId]| {
        Scenario::new()
            .mana(P0, ManaType::Red, 3)
            .graveyard(P0, graveyard)
            .hand(P0, &[HEARTH_ELEMENTAL_STOKE_GENIUS])
            .build()
    };
    // An instant, a sorcery and an Adventure creature: {2}{R}. A creature
    // card doesn't count.
    let s = setup(&[SHOCK, CUT_IN, BELLOWING_BRUISER_BEAT_A_PATH, GRIZZLY_BEARS]);
    let s = resolve_top(&cast(
        &s,
        P0,
        &HEARTH_ELEMENTAL_STOKE_GENIUS,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        s.find_on_battlefield(P0, &HEARTH_ELEMENTAL_STOKE_GENIUS)
            .is_some()
    );
    // Only a creature in the graveyard: no reduction.
    let s = setup(&[GRIZZLY_BEARS]);
    assert!(
        try_cast(
            &s,
            P0,
            &HEARTH_ELEMENTAL_STOKE_GENIUS,
            vec![],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn stoke_genius_discards_the_hand_and_draws_two() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 2)
        .hand(
            P0,
            &[HEARTH_ELEMENTAL_STOKE_GENIUS, ISLAND, ISLAND, GRIZZLY_BEARS],
        )
        .library(P0, &[PLAINS, PLAINS, PLAINS])
        .build();
    let card = s.find_in_hand(P0, &HEARTH_ELEMENTAL_STOKE_GENIUS).unwrap();
    let s = cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
    assert_eq!(s.player(P0).graveyard.len(), 3, "hand discarded");
}

/// Kindled Heroism: "Target creature gets +1/+0 and gains first strike until
/// end of turn. Scry 1."
#[test]
fn kindled_heroism_pumps_gives_first_strike_and_scries() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[KINDLED_HEROISM])
        .library(P0, &[PLAINS, ISLAND])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KINDLED_HEROISM,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(3));
    assert_eq!(s.toughness(bears), Some(2));
    assert!(s.has_keyword(bears, Keyword::FirstStrike));
    assert!(s.pending.is_some(), "scry 1");
    let s = keep_all(&s);
    assert!(s.pending.is_none());
}

/// Redcap Thief: "When this creature enters, create a Treasure token."
#[test]
fn redcap_thief_makes_a_treasure() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 3)
        .hand(P0, &[REDCAP_THIEF])
        .build();
    let s = resolve_top(&cast(&s, P0, &REDCAP_THIEF, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(permanents_named(&s, P0, "Treasure Token").len(), 1);
}

/// Skewer Slinger: "Reach. Whenever this creature blocks or becomes blocked
/// by a creature, this creature deals 1 damage to that creature."
#[test]
fn skewer_slinger_pings_the_creature_it_blocks_or_is_blocked_by() {
    // Becomes blocked.
    let s = Scenario::new()
        .battlefield(P0, &[SKEWER_SLINGER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let slinger = s.find_on_battlefield(P0, &SKEWER_SLINGER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[slinger], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, bears, slinger);
    let s = resolve_top(&s);
    assert_eq!(s.object(bears).unwrap().damage, 1);
    assert_eq!(s.object(slinger).unwrap().damage, 0);

    // Blocks.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SKEWER_SLINGER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let slinger = s.find_on_battlefield(P0, &SKEWER_SLINGER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[bears], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P0, slinger, bears);
    let s = resolve_top(&s);
    assert_eq!(s.object(bears).unwrap().damage, 1);
}

/// Song of Totentanz: "Create X 1/1 black Rat creature tokens with 'This
/// token can't block.' Creatures you control gain haste until end of turn."
#[test]
fn song_of_totentanz_makes_hasty_rats() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 3)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SONG_OF_TOTENTANZ])
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &SONG_OF_TOTENTANZ,
        vec![],
        2,
        Payment::from_pool(),
    ));
    let rats = permanents_named(&s, P0, "Rat Token");
    assert_eq!(rats.len(), 2);
    for rat in rats {
        assert!(s.has_keyword(rat, Keyword::Haste));
    }
    assert!(s.has_keyword(mine, Keyword::Haste));
    assert!(!s.has_keyword(theirs, Keyword::Haste));
}

#[test]
fn song_of_totentanz_with_zero_makes_no_rats() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .hand(P0, &[SONG_OF_TOTENTANZ])
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &SONG_OF_TOTENTANZ,
        vec![],
        0,
        Payment::from_pool(),
    ));
    assert!(permanents_named(&s, P0, "Rat Token").is_empty());
}

/// Stonesplitter Bolt: "deals X damage to target creature or planeswalker.
/// If this spell was bargained, it deals twice X damage to that permanent
/// instead."
#[test]
fn stonesplitter_bolt_doubles_when_bargained() {
    let setup = || {
        Scenario::new()
            .mana(P0, ManaType::Red, 3)
            .battlefield(P0, &[FOUNTAINPORT_BELL])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[STONESPLITTER_BOLT])
            .build()
    };
    let s = setup();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bell = s.find_on_battlefield(P0, &FOUNTAINPORT_BELL).unwrap();
    // Not bargained: X = 2 doesn't kill a 3/3.
    let plain = resolve_top(&cast_x(
        &s,
        P0,
        &STONESPLITTER_BOLT,
        vec![Target::Object(giant)],
        2,
        Payment::from_pool(),
    ));
    assert_eq!(plain.object(giant).unwrap().damage, 2);
    assert!(plain.find_on_battlefield(P0, &FOUNTAINPORT_BELL).is_some());
    // Bargained: twice X = 4 does.
    let card = s.find_in_hand(P0, &STONESPLITTER_BOLT).unwrap();
    let bargained = act(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Object(giant)])
            .x(2)
            .payment(bargain_with(bell))
            .build(),
    );
    let bargained = resolve_top(&bargained);
    assert!(bargained.find_on_battlefield(P1, &HILL_GIANT).is_none());
    // A player isn't a legal target.
    assert!(
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Player(P1)])
                .x(2)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Tattered Ratter: "Whenever a Rat you control becomes blocked, it gets
/// +2/+0 until end of turn."
#[test]
fn tattered_ratter_pumps_a_blocked_rat_only() {
    let blocked_power = |attacker: &str| {
        let s = Scenario::new()
            .permanent(P0, rat_token())
            .battlefield(P0, &[TATTERED_RATTER, GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .build();
        let id = if attacker == "Rat" {
            permanents_named(&s, P0, "Rat Token")[0]
        } else {
            s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap()
        };
        let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let s = attack(&s, P0, &[id], P1);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        });
        let s = block(&s, P1, giant, id);
        let s = if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        };
        s.power(id).unwrap()
    };
    assert_eq!(blocked_power("Rat"), 3);
    assert_eq!(blocked_power("Bears"), 2);
}

/// Raging Battle Mouse: "The second spell you cast each turn costs {1} less
/// to cast." and the celebration pump.
#[test]
fn raging_battle_mouse_discounts_the_second_spell() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 3)
        .battlefield(P0, &[RAGING_BATTLE_MOUSE])
        .hand(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .build();
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    // {1}{G} for the first; the second costs {G} (3 mana in all).
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(permanents_named(&s, P0, "Grizzly Bears").len(), 2);

    let s = Scenario::new()
        .mana(P0, ManaType::Green, 3)
        .hand(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .build();
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err());
}

#[test]
fn raging_battle_mouse_pumps_a_creature_when_celebrating() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 4)
        .battlefield(P0, &[RAGING_BATTLE_MOUSE])
        .hand(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .build();
    let mouse = s.find_on_battlefield(P0, &RAGING_BATTLE_MOUSE).unwrap();
    let s = celebrate_then_combat(&s, 2);
    let s = choose_targets(&s, P0, vec![Target::Object(mouse)]);
    let s = resolve_top(&s);
    assert_eq!((s.power(mouse), s.toughness(mouse)), (Some(3), Some(2)));
}

/// Korvold and the Noble Thief: "I, II — Create a Treasure token. III —
/// Exile the top three cards of target opponent's library. You may play
/// those cards this turn."
#[test]
fn korvold_and_the_noble_thief_makes_treasures_then_steals_cards() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 4)
        .hand(P0, &[KORVOLD_AND_THE_NOBLE_THIEF])
        .build();
    let s = cast(
        &s,
        P0,
        &KORVOLD_AND_THE_NOBLE_THIEF,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert_eq!(permanents_named(&s, P0, "Treasure Token").len(), 1);

    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[KORVOLD_AND_THE_NOBLE_THIEF, MOUNTAIN])
        .counters(P0, &KORVOLD_AND_THE_NOBLE_THIEF, CounterKind::lore(), 1)
        .library(P0, &[ISLAND, ISLAND])
        .library(P1, &[LIGHTNING_BOLT, MOUNTAIN, ISLAND, PLAINS])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).library.len(), 1);
    let exiled_cards: Vec<_> = s
        .exile
        .iter()
        .filter(|id| s.object(**id).unwrap().owner == P1)
        .copied()
        .collect();
    assert_eq!(exiled_cards.len(), 3);
    // You may cast the exiled Lightning Bolt (this turn) with your own mana.
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            bolt,
            vec![Target::Player(P1)],
            Payment::tap(&[mountain]),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 17);
}

/// Merry Bards: "When this creature enters, you may pay {1}. When you do,
/// create a Young Hero Role token attached to target creature you control."
#[test]
fn merry_bards_pays_one_for_a_young_hero_role() {
    let setup = || {
        Scenario::new()
            .mana(P0, ManaType::Red, 4)
            .battlefield(P0, &[GRIZZLY_BEARS, PLAINS])
            .hand(P0, &[MERRY_BARDS])
            .build()
    };
    let s = resolve_top(&cast(
        &setup(),
        P0,
        &MERRY_BARDS,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let s = pay(&s, P0, Some(Payment::tap(&[plains])));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    let role = s.find_on_battlefield_named(P0, "Young Hero").unwrap();
    assert_eq!(s.object(role).unwrap().attached_to, Some(bears));

    // Declined: no Role.
    let s = resolve_top(&cast(
        &setup(),
        P0,
        &MERRY_BARDS,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = pay(&s, P0, None);
    assert!(s.find_on_battlefield_named(P0, "Young Hero").is_none());
}

/// Minecart Daredevil // Ride the Rails: "Target creature gets +2/+1 until
/// end of turn."
#[test]
fn ride_the_rails_pumps_then_the_daredevil_is_cast_from_exile() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 5)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[MINECART_DAREDEVIL_RIDE_THE_RAILS])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let card = s
        .find_in_hand(P0, &MINECART_DAREDEVIL_RIDE_THE_RAILS)
        .unwrap();
    let s = resolve_top(
        &cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(3)));
    let daredevil = exiled(&s, &MINECART_DAREDEVIL_RIDE_THE_RAILS);
    let s = resolve_top(&cast_from(&s, P0, daredevil, vec![], Payment::from_pool()).unwrap());
    let daredevil = s
        .find_on_battlefield(P0, &MINECART_DAREDEVIL_RIDE_THE_RAILS)
        .unwrap();
    assert_eq!(
        (s.power(daredevil), s.toughness(daredevil)),
        (Some(4), Some(2))
    );
}

/// Ratcatcher Trainee: "During your turn, this creature has first strike."
/// Pest Problem: "Create two 1/1 black Rat creature tokens."
#[test]
fn ratcatcher_trainee_has_first_strike_only_on_your_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[RATCATCHER_TRAINEE_PEST_PROBLEM])
        .build();
    let trainee = s
        .find_on_battlefield(P0, &RATCATCHER_TRAINEE_PEST_PROBLEM)
        .unwrap();
    assert!(s.has_keyword(trainee, Keyword::FirstStrike));
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[RATCATCHER_TRAINEE_PEST_PROBLEM])
        .build();
    let trainee = s
        .find_on_battlefield(P0, &RATCATCHER_TRAINEE_PEST_PROBLEM)
        .unwrap();
    assert!(!s.has_keyword(trainee, Keyword::FirstStrike));
}

#[test]
fn pest_problem_makes_two_rats_then_the_trainee_is_cast_from_exile() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 5)
        .hand(P0, &[RATCATCHER_TRAINEE_PEST_PROBLEM])
        .build();
    let card = s
        .find_in_hand(P0, &RATCATCHER_TRAINEE_PEST_PROBLEM)
        .unwrap();
    let s = resolve_top(&cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert_eq!(permanents_named(&s, P0, "Rat Token").len(), 2);
    let trainee = exiled(&s, &RATCATCHER_TRAINEE_PEST_PROBLEM);
    let s = resolve_top(&cast_from(&s, P0, trainee, vec![], Payment::from_pool()).unwrap());
    assert!(
        s.find_on_battlefield(P0, &RATCATCHER_TRAINEE_PEST_PROBLEM)
            .is_some()
    );
}

/// Realm-Scorcher Hellkite: "Bargain. Flying, haste. When this creature
/// enters, if it was bargained, add four mana in any combination of colors.
/// {1}{R}: This creature deals 1 damage to any target."
#[test]
fn realm_scorcher_hellkite_adds_four_mana_only_when_bargained() {
    let setup = || {
        Scenario::new()
            .mana(P0, ManaType::Red, 6)
            .battlefield(P0, &[FOUNTAINPORT_BELL])
            .hand(P0, &[REALM_SCORCHER_HELLKITE])
            .build()
    };
    let s = setup();
    let bell = s.find_on_battlefield(P0, &FOUNTAINPORT_BELL).unwrap();
    let plain = resolve_top(&cast(
        &s,
        P0,
        &REALM_SCORCHER_HELLKITE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(plain.stack.is_empty(), "no trigger without bargain");
    let hellkite = plain
        .find_on_battlefield(P0, &REALM_SCORCHER_HELLKITE)
        .unwrap();
    assert!(plain.has_keyword(hellkite, Keyword::Flying));
    assert!(plain.has_keyword(hellkite, Keyword::Haste));

    let card = s.find_in_hand(P0, &REALM_SCORCHER_HELLKITE).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, card)
            .payment(bargain_with(bell))
            .build(),
    ));
    assert_eq!(s.stack.len(), 1, "the bargained trigger");
    let s = resolve_top(&s);
    // Any combination of four mana: answer with the pending choice.
    let mut s = s;
    while s.pending.is_some() {
        s = option(&s, P0, 3);
    }
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 4);
    // The activated ability: {1}{R}: 1 damage to any target.
    let hellkite = s.find_on_battlefield(P0, &REALM_SCORCHER_HELLKITE).unwrap();
    let index = ability_index(&s, hellkite, "1 damage to any target");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            hellkite,
            index,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 19);
}

/// Rotisserie Elemental: "Menace. Whenever this creature deals combat damage
/// to a player, put a skewer counter on this creature. Then you may
/// sacrifice it. If you do, exile the top X cards of your library, where X is
/// the number of skewer counters on this creature. You may play those cards
/// this turn."
#[test]
fn rotisserie_elemental_sacrifices_for_cards_by_skewer_counters() {
    let setup = || {
        Scenario::new()
            .battlefield(P0, &[ROTISSERIE_ELEMENTAL, MOUNTAIN])
            .library(P0, &[LIGHTNING_BOLT, ISLAND])
            .build()
    };
    let s = setup();
    let elemental = s.find_on_battlefield(P0, &ROTISSERIE_ELEMENTAL).unwrap();
    let s = hit_unblocked(&s, elemental);
    let s = resolve_top(&s);
    // Decline: it stays with a skewer counter.
    let s = choose(&s, P0, vec![]);
    let e = s.find_on_battlefield(P0, &ROTISSERIE_ELEMENTAL).unwrap();
    assert_eq!(
        s.object(e)
            .unwrap()
            .counter(&CounterKind::Named("skewer".to_string())),
        1
    );

    // Sacrifice: exile X = 1 card and play it.
    let s = setup();
    let elemental = s.find_on_battlefield(P0, &ROTISSERIE_ELEMENTAL).unwrap();
    let s = hit_unblocked(&s, elemental);
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![elemental]);
    assert!(s.find_on_battlefield(P0, &ROTISSERIE_ELEMENTAL).is_none());
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    assert_eq!(s.player(P0).library.len(), 1);
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            bolt,
            vec![Target::Player(P1)],
            Payment::tap(&[mountain]),
        )
        .unwrap(),
    );
    assert_eq!(
        s.player(P1).life,
        16,
        "1 combat damage, then Lightning Bolt"
    );
}

/// Twisted Fealty: "Gain control of target creature until end of turn.
/// Untap that creature. It gains haste until end of turn. Create a Wicked
/// Role token attached to up to one target creature."
#[test]
fn twisted_fealty_steals_a_creature_and_may_give_a_wicked_role() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 3)
        .battlefield_tapped(P1, &[SERRA_ANGEL])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[TWISTED_FEALTY])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TWISTED_FEALTY,
        vec![Target::Object(angel), Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(angel).unwrap().controller, P0);
    assert!(!s.object(angel).unwrap().tapped);
    assert!(s.has_keyword(angel, Keyword::Haste));
    let role = s.find_on_battlefield_named(P0, "Wicked").unwrap();
    assert_eq!(s.object(role).unwrap().attached_to, Some(bears));
}

#[test]
fn twisted_fealty_may_put_the_role_on_an_opponents_creature() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 3)
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .hand(P0, &[TWISTED_FEALTY])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TWISTED_FEALTY,
        vec![Target::Object(angel), Target::Object(bears)],
        Payment::from_pool(),
    ));
    let role = s.find_on_battlefield_named(P0, "Wicked").unwrap();
    assert_eq!(s.object(role).unwrap().attached_to, Some(bears));
    assert_eq!(s.object(bears).unwrap().controller, P1);
    // Without the optional target: no Role.
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 3)
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[TWISTED_FEALTY])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TWISTED_FEALTY,
        vec![Target::Object(angel), Target::Unchosen],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield_named(P0, "Wicked").is_none());
}

/// Two-Headed Hunter // Twice the Rage: "Target creature gains double strike
/// until end of turn."
#[test]
fn twice_the_rage_gives_double_strike_then_the_hunter_is_cast_from_exile() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 7)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[TWO_HEADED_HUNTER_TWICE_THE_RAGE])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let card = s
        .find_in_hand(P0, &TWO_HEADED_HUNTER_TWICE_THE_RAGE)
        .unwrap();
    let s = resolve_top(
        &cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(bears, Keyword::DoubleStrike));
    let hunter = exiled(&s, &TWO_HEADED_HUNTER_TWICE_THE_RAGE);
    let s = resolve_top(&cast_from(&s, P0, hunter, vec![], Payment::from_pool()).unwrap());
    let hunter = s
        .find_on_battlefield(P0, &TWO_HEADED_HUNTER_TWICE_THE_RAGE)
        .unwrap();
    assert_eq!((s.power(hunter), s.toughness(hunter)), (Some(5), Some(4)));
    assert!(s.has_keyword(hunter, Keyword::Menace));
}

/// Unruly Catapult: "Defender. {T}: This creature deals 1 damage to each
/// opponent. Whenever you cast an instant or sorcery spell, untap this
/// creature."
#[test]
fn unruly_catapult_pings_and_untaps_when_you_cast_an_instant() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .battlefield(P0, &[UNRULY_CATAPULT])
        .hand(P0, &[SHOCK, GRIZZLY_BEARS])
        .build();
    let catapult = s.find_on_battlefield(P0, &UNRULY_CATAPULT).unwrap();
    let index = ability_index(&s, catapult, "1 damage to each opponent");
    let s = resolve_top(&activate(&s, P0, catapult, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P1).life, 19);
    assert!(s.object(catapult).unwrap().tapped);
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    // The untap trigger resolves above the Shock.
    let s = resolve_top(&s);
    assert!(!s.object(catapult).unwrap().tapped);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
}

/// Virtue of Courage: "Whenever a source you control deals noncombat damage
/// to an opponent, you may exile that many cards from the top of your
/// library. You may play those cards this turn." Embereth Blaze: "deals 2
/// damage to any target."
#[test]
fn virtue_of_courage_exiles_cards_for_noncombat_damage() {
    let setup = || {
        Scenario::new()
            .mana(P0, ManaType::Red, 3)
            .battlefield(P0, &[VIRTUE_OF_COURAGE_EMBERETH_BLAZE])
            .hand(P0, &[SHOCK])
            .library(P0, &[MOUNTAIN, ISLAND, PLAINS])
            .build()
    };
    let s = resolve_top(&cast(
        &setup(),
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).library.len(), 1, "two cards exiled");
    assert_eq!(s.exile.len(), 2);
    // Declined.
    let s = resolve_top(&cast(
        &setup(),
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert_eq!(s.player(P0).library.len(), 3);
    // Damage to a creature doesn't count.
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .battlefield(P0, &[VIRTUE_OF_COURAGE_EMBERETH_BLAZE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SHOCK])
        .library(P0, &[MOUNTAIN])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty() && s.pending.is_none());
}

#[test]
fn embereth_blaze_deals_two_then_the_virtue_is_cast_from_exile() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 7)
        .hand(P0, &[VIRTUE_OF_COURAGE_EMBERETH_BLAZE])
        .build();
    let card = s
        .find_in_hand(P0, &VIRTUE_OF_COURAGE_EMBERETH_BLAZE)
        .unwrap();
    let s = resolve_top(
        &cast_adventure(&s, P0, card, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(s.player(P1).life, 18);
    let virtue = exiled(&s, &VIRTUE_OF_COURAGE_EMBERETH_BLAZE);
    let s = resolve_top(&cast_from(&s, P0, virtue, vec![], Payment::from_pool()).unwrap());
    assert!(
        s.find_on_battlefield(P0, &VIRTUE_OF_COURAGE_EMBERETH_BLAZE)
            .is_some()
    );
}

/// Witch's Mark: "You may discard a card. If you do, draw two cards. Create
/// a Wicked Role token attached to up to one target creature you control."
#[test]
fn witchs_mark_may_loot_two_and_gives_a_wicked_role() {
    let setup = || {
        Scenario::new()
            .mana(P0, ManaType::Red, 2)
            .battlefield(P0, &[GRIZZLY_BEARS])
            .hand(P0, &[WITCHS_MARK, ISLAND])
            .library(P0, &[PLAINS, PLAINS, PLAINS])
            .build()
    };
    let s = setup();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WITCHS_MARK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    // The only card in hand: discarded, two drawn (the discard was optional,
    // asked as "may").
    let s = if s.pending.is_some() {
        let island = s.find_in_hand(P0, &ISLAND).unwrap();
        choose(&s, P0, vec![island])
    } else {
        s
    };
    assert_eq!(s.player(P0).hand.len(), 2);
    let role = s.find_on_battlefield_named(P0, "Wicked").unwrap();
    assert_eq!(s.object(role).unwrap().attached_to, Some(bears));
    // Declined: no cards, still the Role.
    let s = setup();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WITCHS_MARK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_on_battlefield_named(P0, "Wicked").is_some());
}

/// Witchstalker Frenzy: "This spell costs {1} less to cast for each creature
/// that attacked this turn. Witchstalker Frenzy deals 5 damage to target
/// creature."
#[test]
fn witchstalker_frenzy_costs_less_for_each_attacker() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[WITCHSTALKER_FRENZY])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    // Nobody attacked: {3}{R} is too much for two lands.
    let lands = permanents_named(&s, P0, "Mountain");
    assert!(
        try_cast(
            &s,
            P0,
            &WITCHSTALKER_FRENZY,
            vec![Target::Object(angel)],
            Payment::tap(&lands)
        )
        .is_err()
    );
    let bears = permanents_named(&s, P0, "Grizzly Bears");
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &bears, P1);
    // Two attackers: {1}{R}.
    let s = resolve_top(&cast(
        &s,
        P0,
        &WITCHSTALKER_FRENZY,
        vec![Target::Object(angel)],
        Payment::tap(&lands),
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
}

/// Become Brutes: "One or two target creatures each gain haste until end of
/// turn. For each of those creatures, create a Monster Role token attached to
/// it."
#[test]
fn become_brutes_gives_each_target_haste_and_its_own_monster_role() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 2)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[BECOME_BRUTES])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BECOME_BRUTES,
        vec![Target::Object(bears), Target::Object(giant)],
        Payment::from_pool(),
    ));
    for id in [bears, giant] {
        assert!(s.has_keyword(id, Keyword::Haste));
        assert!(s.has_keyword(id, Keyword::Trample));
    }
    assert_eq!(permanents_named(&s, P0, "Monster").len(), 2);
    assert_eq!(s.power(bears), Some(3));
    // One target only.
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 2)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[BECOME_BRUTES])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BECOME_BRUTES,
        vec![Target::Object(bears), Target::Unchosen],
        Payment::from_pool(),
    ));
    assert_eq!(permanents_named(&s, P0, "Monster").len(), 1);
}

/// Charging Hooligan: "Whenever this creature attacks, it gets +1/+0 until
/// end of turn for each attacking creature. If a Rat is attacking, this
/// creature gains trample until end of turn."
#[test]
fn charging_hooligan_grows_per_attacker_and_tramples_with_a_rat() {
    let attack_with = |rat: bool| {
        let mut sc = Scenario::new().battlefield(P0, &[CHARGING_HOOLIGAN, GRIZZLY_BEARS]);
        if rat {
            sc = sc.permanent(P0, rat_token());
        }
        let s = sc.build();
        let hooligan = s.find_on_battlefield(P0, &CHARGING_HOOLIGAN).unwrap();
        let mut attackers = vec![hooligan, s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap()];
        if rat {
            attackers.push(permanents_named(&s, P0, "Rat Token")[0]);
        }
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let s = attack(&s, P0, &attackers, P1);
        let s = resolve_top(&s);
        (
            s.power(hooligan).unwrap(),
            s.has_keyword(hooligan, Keyword::Trample),
        )
    };
    assert_eq!(attack_with(false), (5, false));
    assert_eq!(attack_with(true), (6, true));
}

/// Ogre Chitterlord: "Menace. Whenever this creature enters or attacks,
/// create two 1/1 black Rat creature tokens with 'This token can't block.'
/// Then if you control five or more Rats, each Rat you control gets +2/+0
/// until end of turn."
#[test]
fn ogre_chitterlord_makes_rats_and_pumps_them_with_five() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 6)
        .hand(P0, &[OGRE_CHITTERLORD])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OGRE_CHITTERLORD,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let rats = permanents_named(&s, P0, "Rat Token");
    assert_eq!(rats.len(), 2);
    assert_eq!(s.power(rats[0]), Some(1), "fewer than five Rats");

    let s = Scenario::new()
        .mana(P0, ManaType::Red, 6)
        .permanent(P0, rat_token())
        .permanent(P0, rat_token())
        .permanent(P0, rat_token())
        .permanent(P1, rat_token())
        .permanent(P1, rat_token())
        .hand(P0, &[OGRE_CHITTERLORD])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OGRE_CHITTERLORD,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let mine = permanents_named(&s, P0, "Rat Token");
    assert_eq!(mine.len(), 5);
    for rat in mine {
        assert_eq!(s.power(rat), Some(3));
    }
    for rat in permanents_named(&s, P1, "Rat Token") {
        assert_eq!(s.power(rat), Some(1), "only your Rats");
    }
}

fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

// ----- Red cards with an Adventure of another colour --------------------------

/// Decadent Dragon: "Flying, trample. Whenever this creature attacks, create
/// a Treasure token."
#[test]
fn decadent_dragon_makes_a_treasure_when_it_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[DECADENT_DRAGON_EXPENSIVE_TASTE])
        .build();
    let dragon = s
        .find_on_battlefield(P0, &DECADENT_DRAGON_EXPENSIVE_TASTE)
        .unwrap();
    assert!(s.has_keyword(dragon, Keyword::Flying));
    assert!(s.has_keyword(dragon, Keyword::Trample));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(permanents_named(&s, P0, "Treasure Token").is_empty());
    let s = attack(&s, P0, &[dragon], P1);
    let s = resolve_all(&s);
    assert_eq!(permanents_named(&s, P0, "Treasure Token").len(), 1);
}

/// Expensive Taste: "Exile the top two cards of target opponent's library face
/// down. You may look at and play those cards for as long as they remain
/// exiled."
#[test]
fn expensive_taste_lets_you_play_two_of_their_cards() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 3)
        .hand(P0, &[DECADENT_DRAGON_EXPENSIVE_TASTE])
        .battlefield(P0, &[MOUNTAIN])
        .library(P1, &[LIGHTNING_BOLT, MOUNTAIN, ISLAND])
        .build();
    let card = s
        .find_in_hand(P0, &DECADENT_DRAGON_EXPENSIVE_TASTE)
        .unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    // A player isn't enough: the target is an opponent.
    assert!(cast_adventure(&s, P0, card, vec![Target::Player(P0)], Payment::from_pool()).is_err());
    let s = resolve_top(
        &cast_adventure(&s, P0, card, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(s.player(P1).library.len(), 1);
    // Their Lightning Bolt, cast by you, for as long as it stays exiled.
    let bolt_is_playable = |id: ObjectId| {
        cast_from(
            &s,
            P0,
            id,
            vec![Target::Player(P1)],
            Payment::tap(&[mountain]),
        )
        .is_ok()
    };
    let playable = s
        .exile
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().owner == P1)
        .filter(|id| bolt_is_playable(*id))
        .count();
    assert_eq!(playable, 1, "the Lightning Bolt, not the land");
    // The Dragon is cast later from exile too.
    let dragon = exiled(&s, &DECADENT_DRAGON_EXPENSIVE_TASTE);
    assert!(s.object(dragon).is_some());
}

/// Imodane's Recruiter: "When this creature enters, creatures you control get
/// +1/+0 and gain haste until end of turn." Train Troops: "Create two 2/2
/// white Knight creature tokens with vigilance."
#[test]
fn imodanes_recruiter_pumps_and_hastes_your_creatures() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 3)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[IMODANES_RECRUITER_TRAIN_TROOPS])
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_all(&cast(
        &s,
        P0,
        &IMODANES_RECRUITER_TRAIN_TROOPS,
        vec![],
        Payment::from_pool(),
    ));
    let recruiter = s
        .find_on_battlefield(P0, &IMODANES_RECRUITER_TRAIN_TROOPS)
        .unwrap();
    assert_eq!(s.power(mine), Some(3));
    assert_eq!(s.power(recruiter), Some(3), "it counts itself");
    assert!(s.has_keyword(recruiter, Keyword::Haste));
    assert_eq!(s.power(theirs), Some(2));
    assert!(!s.has_keyword(theirs, Keyword::Haste));
}

#[test]
fn train_troops_makes_two_knights_then_the_recruiter_is_cast_from_exile() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 5)
        .mana(P0, ManaType::Red, 3)
        .hand(P0, &[IMODANES_RECRUITER_TRAIN_TROOPS])
        .build();
    let card = s
        .find_in_hand(P0, &IMODANES_RECRUITER_TRAIN_TROOPS)
        .unwrap();
    let s = resolve_top(&cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let knights = permanents_named(&s, P0, "Knight Token");
    assert_eq!(knights.len(), 2);
    assert!(s.has_keyword(knights[0], Keyword::Vigilance));
    let recruiter = exiled(&s, &IMODANES_RECRUITER_TRAIN_TROOPS);
    let s = resolve_all(&cast_from(&s, P0, recruiter, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(knights[0]), Some(3), "the Knights get +1/+0 too");
}

/// Kellan, the Fae-Blooded: "Double strike. Other creatures you control get
/// +1/+0 for each Aura and Equipment attached to Kellan."
#[test]
fn kellan_pumps_other_creatures_for_each_attachment() {
    let s = Scenario::new()
        .battlefield(P0, &[KELLAN_THE_FAE_BLOODED_BIRTHRIGHT_BOON, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &HOLY_ARMOR, P0, &KELLAN_THE_FAE_BLOODED_BIRTHRIGHT_BOON)
        .attached(
            P0,
            &BESPOKE_BATTLEGARB,
            P0,
            &KELLAN_THE_FAE_BLOODED_BIRTHRIGHT_BOON,
        )
        // Attached to something else: doesn't count.
        .attached(P0, &PACIFISM, P1, &GRIZZLY_BEARS)
        .build();
    let kellan = s
        .find_on_battlefield(P0, &KELLAN_THE_FAE_BLOODED_BIRTHRIGHT_BOON)
        .unwrap();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(kellan, Keyword::DoubleStrike));
    assert_eq!(s.power(mine), Some(4), "two attachments");
    assert_eq!(s.power(theirs), Some(2));
    // Kellan doesn't pump himself (+2 only from the Equipment).
    assert_eq!(s.power(kellan), Some(4));
}

/// Birthright Boon: "Search your library for an Aura or Equipment card, reveal
/// it, put it into your hand, then shuffle."
#[test]
fn birthright_boon_finds_an_aura_or_equipment() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 2)
        .hand(P0, &[KELLAN_THE_FAE_BLOODED_BIRTHRIGHT_BOON])
        .library(P0, &[ISLAND, SHOCK, BESPOKE_BATTLEGARB, HOLY_ARMOR])
        .build();
    let card = s
        .find_in_hand(P0, &KELLAN_THE_FAE_BLOODED_BIRTHRIGHT_BOON)
        .unwrap();
    let s = resolve_top(&cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let shock = find_in_library(&s, P0, &SHOCK).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![shock]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let armor = find_in_library(&s, P0, &HOLY_ARMOR).unwrap();
    let s = choose(&s, P0, vec![armor]);
    assert!(s.find_in_hand(P0, &HOLY_ARMOR).is_some());
}

/// Picnic Ruiner: "Whenever this creature attacks while you control a creature
/// with power 4 or greater, this creature gains double strike until end of
/// turn."
#[test]
fn picnic_ruiner_gains_double_strike_with_a_big_creature() {
    let attack_with = |big: bool| {
        let mine = if big { vec![SERRA_ANGEL] } else { vec![] };
        let s = Scenario::new()
            .battlefield(P0, &[PICNIC_RUINER_STOLEN_GOODIES])
            .battlefield(P0, &mine)
            .build();
        let ruiner = s
            .find_on_battlefield(P0, &PICNIC_RUINER_STOLEN_GOODIES)
            .unwrap();
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let s = attack(&s, P0, &[ruiner], P1);
        let s = resolve_all(&s);
        s.has_keyword(ruiner, Keyword::DoubleStrike)
    };
    assert!(attack_with(true));
    assert!(!attack_with(false));
}

/// Ruling: with a creature with power 4 or greater as Picnic Ruiner attacks,
/// it doesn't matter whether you still control one as the ability resolves
/// (rule 603.2: "attacks while" is part of the trigger event, not an
/// intervening "if").
#[test]
fn picnic_ruiner_keeps_double_strike_when_the_big_creature_leaves() {
    let s = Scenario::new()
        .battlefield(P0, &[PICNIC_RUINER_STOLEN_GOODIES, SERRA_ANGEL, ISLAND])
        .hand(P0, &[UNSUMMON])
        .build();
    let ruiner = s
        .find_on_battlefield(P0, &PICNIC_RUINER_STOLEN_GOODIES)
        .unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[ruiner], P1);
    assert_eq!(s.stack.len(), 1, "the attack trigger");
    let s = cast(
        &s,
        P0,
        &UNSUMMON,
        vec![Target::Object(angel)],
        Payment::tap(&[island]),
    );
    let s = resolve_all(&s);
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert!(s.has_keyword(ruiner, Keyword::DoubleStrike));
}

/// Ruling: "You can cast Stolen Goodies with no targets": it's exiled as it
/// resolves and Picnic Ruiner can be cast from exile later.
#[test]
fn stolen_goodies_may_be_cast_with_no_targets() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 4)
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .hand(P0, &[PICNIC_RUINER_STOLEN_GOODIES])
        .build();
    let card = s.find_in_hand(P0, &PICNIC_RUINER_STOLEN_GOODIES).unwrap();
    let s = resolve_top(&cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let exiled = s
        .exile
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.oracle_id == Some(PICNIC_RUINER_STOLEN_GOODIES))
        .expect("on an adventure");
    let mountains: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Mountain")
        .map(|o| o.id)
        .collect();
    let s = resolve_top(&cast_from(&s, P0, exiled, vec![], Payment::tap(&mountains)).unwrap());
    assert!(
        s.find_on_battlefield(P0, &PICNIC_RUINER_STOLEN_GOODIES)
            .is_some()
    );
}

/// Stolen Goodies: "Distribute three +1/+1 counters among any number of target
/// creatures you control."
#[test]
fn stolen_goodies_distributes_three_counters() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 4)
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[PICNIC_RUINER_STOLEN_GOODIES])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let card = s.find_in_hand(P0, &PICNIC_RUINER_STOLEN_GOODIES).unwrap();
    // Only your creatures.
    assert!(
        cast_adventure(
            &s,
            P0,
            card,
            vec![
                Target::Object(theirs),
                Target::Object(bears),
                Target::Object(bears)
            ],
            Payment::from_pool()
        )
        .is_err()
    );
    // A repeated target gets that many: two on the Bears, one on the Giant.
    let s = resolve_top(
        &cast_adventure(
            &s,
            P0,
            card,
            vec![
                Target::Object(bears),
                Target::Object(bears),
                Target::Object(giant),
            ],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2
    );
    assert_eq!(
        s.object(giant)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

/// Scalding Viper: "Whenever an opponent casts a spell with mana value 3 or
/// less, this creature deals 1 damage to that player." Steam Clean: "Return
/// target nonland permanent to its owner's hand."
#[test]
fn scalding_viper_pings_an_opponent_casting_a_cheap_spell() {
    let s = Scenario::new()
        .active_player(P1)
        .mana(P1, ManaType::Green, 7)
        .battlefield(P0, &[SCALDING_VIPER_STEAM_CLEAN])
        .hand(P1, &[GRIZZLY_BEARS, BEANSTALK_WURM_PLANT_BEANS])
        .build();
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2, "the Viper's trigger above the Bears");
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    let s = resolve_all(&s);
    // Mana value 5: no trigger.
    let s = cast(
        &s,
        P1,
        &BEANSTALK_WURM_PLANT_BEANS,
        vec![],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);
    // Your own spells don't trigger it.
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 2)
        .battlefield(P0, &[SCALDING_VIPER_STEAM_CLEAN])
        .hand(P0, &[GRIZZLY_BEARS])
        .build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
}

#[test]
fn steam_clean_bounces_a_nonland_permanent_then_the_viper_is_cast_from_exile() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Red, 2)
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST])
        .hand(P0, &[SCALDING_VIPER_STEAM_CLEAN])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let card = s.find_in_hand(P0, &SCALDING_VIPER_STEAM_CLEAN).unwrap();
    assert!(
        cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    let viper = exiled(&s, &SCALDING_VIPER_STEAM_CLEAN);
    let s = resolve_top(&cast_from(&s, P0, viper, vec![], Payment::from_pool()).unwrap());
    assert!(
        s.find_on_battlefield(P0, &SCALDING_VIPER_STEAM_CLEAN)
            .is_some()
    );
}

/// A split card exiled with Expensive Taste is cast as either half.
#[test]
fn expensive_taste_casts_a_half_of_a_split_card() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 4)
        .hand(P0, &[DECADENT_DRAGON_EXPENSIVE_TASTE])
        .library(P1, &[PAIN_SUFFERING, FOREST])
        .hand(P1, &[ISLAND])
        .build();
    let card = s
        .find_in_hand(P0, &DECADENT_DRAGON_EXPENSIVE_TASTE)
        .unwrap();
    let at = vec![Target::Player(P1)];
    let taste = cast_adventure(&s, P0, card, at.clone(), Payment::from_pool());
    let s = resolve_top(&taste.unwrap());
    let card = exiled(&s, &PAIN_SUFFERING);
    assert!(queries::can_cast(&s, card, false, Some(SplitHalf::Left)));
    let pain = GameAction::cast(P0, card)
        .half(SplitHalf::Left)
        .targets(at)
        .payment(Payment::from_pool());
    let s = resolve_stack(&act(&s, pain.build()));
    assert!(s.player(P1).hand.is_empty());
}
