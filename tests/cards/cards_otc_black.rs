//! Behaviour tests for the black Outlaws of Thunder Junction Commander (OTC)
//! cards, each checked against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn black(n: u32) -> Scenario {
    Scenario::new().mana(P0, ManaType::Black, n)
}

/// A 1/1 red Mercenary token (an outlaw).
fn mercenary() -> CardDefinition {
    mtg_engine::cards::tokens::token(&mtg_engine::cards::token_ids::MERCENARY).unwrap()
}

/// The two-mana ability of `source`, the last one it has.
fn two_mana(s: &GameState, player: PlayerId, source: ObjectId, mana: ManaType) -> GameState {
    let last = s.abilities_of(source).len() - 1;
    let s = activate_for_mana(s, player, source, last, Payment::from_pool(), mana).unwrap();
    assert_eq!(s.player(player).mana_pool.get(mana), 2);
    s
}

/// Back in Town: "Return X target outlaw creature cards from your graveyard
/// to the battlefield."
#[test]
fn back_in_town_returns_x_outlaws() {
    let s = black(5)
        .hand(P0, &[BACK_IN_TOWN])
        .graveyard(P0, &[KROVIKAN_SCOUNDREL, BOG_SMUGGLERS, GRIZZLY_BEARS])
        .graveyard(P1, &[KROVIKAN_SCOUNDREL])
        .build();
    let card = |card: &OracleId| Target::Object(s.find_in_graveyard(P0, card).unwrap());
    let theirs = Target::Object(s.find_in_graveyard(P1, &KROVIKAN_SCOUNDREL).unwrap());
    let spell = s.find_in_hand(P0, &BACK_IN_TOWN).unwrap();
    let try_with = |targets: Vec<Target>| {
        apply(
            &s,
            GameAction::cast(P0, spell)
                .targets(targets)
                .x(2)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    let rogue = card(&KROVIKAN_SCOUNDREL);
    let smugglers = card(&BOG_SMUGGLERS);
    assert!(try_with(vec![rogue]).is_err(), "exactly X targets");
    assert!(
        try_with(vec![rogue, card(&GRIZZLY_BEARS)]).is_err(),
        "a Bear is no outlaw"
    );
    assert!(try_with(vec![rogue, theirs]).is_err(), "your graveyard");
    assert!(try_with(vec![rogue, rogue]).is_err(), "two different cards");
    let s = resolve_top(&try_with(vec![rogue, smugglers]).unwrap());
    bf(&s, P0, &KROVIKAN_SCOUNDREL);
    bf(&s, P0, &BOG_SMUGGLERS);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Charred Graverobber: "When this creature enters, return target outlaw
/// card from your graveyard to your hand."
#[test]
fn charred_graverobber_returns_an_outlaw_card() {
    let s = black(3)
        .hand(P0, &[CHARRED_GRAVEROBBER])
        .graveyard(P0, &[KROVIKAN_SCOUNDREL, GRIZZLY_BEARS])
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let rogue = s.find_in_graveyard(P0, &KROVIKAN_SCOUNDREL).unwrap();
    let s = play(&s, P0, &CHARRED_GRAVEROBBER, vec![]);
    let robber = bf(&s, P0, &CHARRED_GRAVEROBBER);
    assert_eq!(pt(&s, robber), (3, 1), "no counter: it didn't escape");
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears)],
            },
            &ApplyFlags::NONE,
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(rogue)]));
    assert!(s.find_in_hand(P0, &KROVIKAN_SCOUNDREL).is_some());
}

/// Charred Graverobber: "Escape—{3}{B}{B}, Exile four other cards from your
/// graveyard. This creature escapes with a +1/+1 counter on it."
#[test]
fn charred_graverobber_escapes_with_a_counter() {
    let s = black(5)
        .graveyard(P0, &[CHARRED_GRAVEROBBER, FOREST, FOREST, FOREST, FOREST])
        .graveyard(P0, &[KROVIKAN_SCOUNDREL])
        .build();
    let robber = s.find_in_graveyard(P0, &CHARRED_GRAVEROBBER).unwrap();
    let forests: Vec<ObjectId> = s
        .player(P0)
        .graveyard
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.oracle_id == Some(FOREST))
        .collect();
    let paying = |exiled: &[ObjectId]| Payment {
        alternative: Some(AlternativeCost::Escape),
        additional: exiled.iter().map(|id| AdditionalCost::Exile(*id)).collect(),
        ..Payment::from_pool()
    };
    assert!(cast_from(&s, P0, robber, vec![], paying(&forests[..3])).is_err());
    let s = resolve_top(&cast_from(&s, P0, robber, vec![], paying(&forests)).unwrap());
    let robber = bf(&s, P0, &CHARRED_GRAVEROBBER);
    assert_eq!(pt(&s, robber), (4, 2));
    let rogue = s.find_in_graveyard(P0, &KROVIKAN_SCOUNDREL).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(rogue)]));
    assert!(s.find_in_hand(P0, &KROVIKAN_SCOUNDREL).is_some());
    assert_eq!(exiled_owned_by(&s, P0).len(), 4);
}

/// Discreet Retreat: "Enchanted land has '{T}: Add two mana of any one color.
/// Spend this mana only to cast outlaw spells or activate abilities of outlaw
/// sources.'"
#[test]
fn discreet_retreats_mana_is_for_outlaws() {
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP, BONEYARD_DESECRATOR, GRIZZLY_BEARS])
        .attached(P0, &DISCREET_RETREAT, P0, &SWAMP)
        .hand(P0, &[KROVIKAN_SCOUNDREL, DURESS])
        .unknown_library(P0, 3)
        .build();
    let s = two_mana(&s, P0, bf(&s, P0, &SWAMP), ManaType::Black);
    assert!(
        try_cast(
            &s,
            P0,
            &DURESS,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err(),
        "Duress is no outlaw spell"
    );
    // An outlaw spell.
    let cast_it = play(&s, P0, &KROVIKAN_SCOUNDREL, vec![]);
    assert!(cast_it.player(P0).mana_pool.is_empty());
    // An ability of an outlaw source: {1}{B}, sacrifice another creature.
    let desecrator = bf(&s, P0, &BONEYARD_DESECRATOR);
    let i = ability_index(&s, desecrator, "Sacrifice another creature");
    let s = activate(
        &s,
        P0,
        desecrator,
        i,
        vec![],
        sacrificing(bf(&s, P0, &GRIZZLY_BEARS)),
    )
    .unwrap();
    assert!(s.player(P0).mana_pool.is_empty());
}

/// Discreet Retreat's mana doesn't pay for the ability of a source that
/// isn't an outlaw.
#[test]
fn discreet_retreats_mana_doesnt_activate_other_sources() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, SHIVAN_DRAGON])
        .attached(P0, &DISCREET_RETREAT, P0, &MOUNTAIN)
        .build();
    let s = two_mana(&s, P0, bf(&s, P0, &MOUNTAIN), ManaType::Red);
    let dragon = bf(&s, P0, &SHIVAN_DRAGON);
    let i = ability_index(&s, dragon, "{R}");
    assert!(activate(&s, P0, dragon, i, vec![], Payment::from_pool()).is_err());
}

/// Discreet Retreat: "Whenever you cast your first outlaw spell each turn,
/// you draw a card and you lose 1 life."
#[test]
fn discreet_retreat_draws_for_the_first_outlaw_spell() {
    let s = black(8)
        .battlefield(P0, &[SWAMP])
        .attached(P0, &DISCREET_RETREAT, P0, &SWAMP)
        .hand(P0, &[GRIZZLY_BEARS, KROVIKAN_SCOUNDREL, KROVIKAN_SCOUNDREL])
        .mana(P0, ManaType::Green, 1)
        .unknown_library(P0, 5)
        .build();
    // Another spell first: no trigger, and it isn't counted.
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
    let s = resolve_stack(&s);
    let s = cast(&s, P0, &KROVIKAN_SCOUNDREL, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).life, 19);
    assert_eq!(s.player(P0).library.len(), 4);
    let s = cast(&s, P0, &KROVIKAN_SCOUNDREL, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "the second outlaw spell");
}

/// Heartless Conscription: "Exile all creatures. For each card exiled this
/// way, you may play that card for as long as it remains exiled, and mana of
/// any type can be spent to cast that spell. Exile Heartless Conscription."
#[test]
fn heartless_conscription_lets_you_play_every_exiled_card() {
    let s = black(12)
        .hand(P0, &[HEARTLESS_CONSCRIPTION])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[KROVIKAN_SCOUNDREL, DRYAD_ARBOR, SOL_RING])
        .permanent(P1, mercenary())
        .build();
    let s = play(&s, P0, &HEARTLESS_CONSCRIPTION, vec![]);
    exiled(&s, &HEARTLESS_CONSCRIPTION);
    assert!(s.find_in_graveyard(P0, &HEARTLESS_CONSCRIPTION).is_none());
    assert_eq!(s.battlefield.len(), 1, "only Sol Ring is left");
    assert_eq!(s.exile.len(), 4, "the token is gone");
    // {1}{G} with black mana, and an opponent's card.
    let bears = exiled(&s, &GRIZZLY_BEARS);
    let s = resolve_top(&cast_from(&s, P0, bears, vec![], Payment::from_pool()).unwrap());
    bf(&s, P0, &GRIZZLY_BEARS);
    let rogue = exiled(&s, &KROVIKAN_SCOUNDREL);
    let s = resolve_top(&cast_from(&s, P0, rogue, vec![], Payment::from_pool()).unwrap());
    bf(&s, P0, &KROVIKAN_SCOUNDREL);
    // A land card is played.
    let arbor = exiled(&s, &DRYAD_ARBOR);
    let s = act(&s, GameAction::play_land(P0, arbor).build());
    bf(&s, P0, &DRYAD_ARBOR);
}

/// Heartless Conscription's permission lasts while the card is exiled, with
/// the normal timing; only its controller has it.
#[test]
fn heartless_conscription_lasts_past_the_turn() {
    let s = black(8)
        .hand(P0, &[HEARTLESS_CONSCRIPTION])
        .battlefield(P0, &[SWAMP, SWAMP])
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST, FOREST])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = play(&s, P0, &HEARTLESS_CONSCRIPTION, vec![]);
    let bears = exiled(&s, &GRIZZLY_BEARS);
    let theirs = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain && s.priority == Some(P1)
    });
    let forests = theirs.find_all_on_battlefield(P1, &FOREST);
    assert!(cast_from(&theirs, P1, bears, vec![], Payment::tap(&forests)).is_err());
    let theirs = act(&theirs, GameAction::pass(P1));
    let swamps = theirs.find_all_on_battlefield(P0, &SWAMP);
    assert!(
        cast_from(&theirs, P0, bears, vec![], Payment::tap(&swamps)).is_err(),
        "not at sorcery speed"
    );
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && s.priority == Some(P0)
    });
    let s = resolve_top(&cast_from(&s, P0, bears, vec![], Payment::tap(&swamps)).unwrap());
    bf(&s, P0, &GRIZZLY_BEARS);
}

/// Orochi Soul-Reaver: "Ninjutsu {3}{B}. Whenever one or more creatures you
/// control deal combat damage to a player, create a Treasure token and
/// manifest the top card of that player's library."
#[test]
fn orochi_soul_reaver_steals_the_top_card() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, MEMNITE, SWAMP, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[OROCHI_SOUL_REAVER])
        .library(P0, &[FOREST, FOREST])
        .library(P1, &[SERRA_ANGEL, FOREST])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let memnite = bf(&s, P0, &MEMNITE);
    let s = attack(&s, P0, &[bears, memnite], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = act(&s, GameAction::declare_blockers(P1, vec![]).build());
    let card = s.find_in_hand(P0, &OROCHI_SOUL_REAVER).unwrap();
    let index = ability_index(&s, card, "Ninjutsu");
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            card,
            index,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Return(bears)],
                ..Payment::tap(&swamps)
            },
        )
        .unwrap(),
    );
    let reaver = bf(&s, P0, &OROCHI_SOUL_REAVER);
    assert_eq!(
        s.object(reaver).unwrap().attacking,
        Some(AttackTarget::Player(P1))
    );
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.player(P1).life, 14, "5 and 1");
    assert_eq!(s.stack.len(), 1, "once for both creatures");
    let s = resolve_top(&s);
    let angel = *s.battlefield.last().unwrap();
    let o = s.object(angel).unwrap();
    assert!(o.face_down && o.card.oracle_id == Some(SERRA_ANGEL));
    assert_eq!((o.controller, o.owner), (P0, P1));
    assert_eq!(pt(&s, angel), (2, 2));
    assert!(s.find_on_battlefield_named(P0, "Treasure Token").is_some());
    assert_eq!(s.player(P0).library.len(), 2);
    assert_eq!(s.player(P1).library.len(), 1);
}

/// Thieving Varmint: "{T}, Pay 1 life: Add two mana of any one color. Spend
/// this mana only to cast spells you don't own."
#[test]
fn thieving_varmints_mana_is_for_stolen_spells() {
    // Heartless Conscription's permission is the way to a card you don't own.
    let s = black(8)
        .hand(P0, &[HEARTLESS_CONSCRIPTION, KROVIKAN_SCOUNDREL])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[KROVIKAN_SCOUNDREL])
        .build();
    let s = play(&s, P0, &HEARTLESS_CONSCRIPTION, vec![]);
    // The Varmint arrives after it.
    let s = Scenario::new()
        .battlefield(P0, &[THIEVING_VARMINT])
        .add_to(&s);
    let varmint = bf(&s, P0, &THIEVING_VARMINT);
    assert!(s.has_keyword(varmint, Keyword::Deathtouch));
    assert!(s.has_keyword(varmint, Keyword::Lifelink));
    let s = two_mana(&s, P0, varmint, ManaType::Black);
    assert_eq!(s.player(P0).life, 19);
    assert!(s.object(varmint).unwrap().tapped);
    assert!(
        try_cast(&s, P0, &KROVIKAN_SCOUNDREL, vec![], Payment::from_pool()).is_err(),
        "your own card"
    );
    let own = exiled(&s, &GRIZZLY_BEARS);
    assert!(cast_from(&s, P0, own, vec![], Payment::from_pool()).is_err());
    let theirs = exiled(&s, &KROVIKAN_SCOUNDREL);
    let s = resolve_top(&cast_from(&s, P0, theirs, vec![], Payment::from_pool()).unwrap());
    bf(&s, P0, &KROVIKAN_SCOUNDREL);
}
