//! Behaviour tests for the multicolored Final Fantasy Commander (FIC)
//! cards, each checked against its Oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::effect::{DamageTo, Effect, Objects, PlayerRef};
use mtg_engine::*;

/// Runs from P0's main phase to their beginning of combat, stopping with
/// what triggers there on the stack or asking for its targets.
fn to_combat(s: &GameState) -> GameState {
    advance_until(s, |s| {
        s.turn.step == Step::BeginningOfCombat && (s.pending.is_some() || !s.stack.is_empty())
    })
}

/// Runs to P0's end step, stopping with what triggers there on the stack or
/// asking for its targets, or with priority if nothing did.
fn to_end(s: &GameState) -> GameState {
    advance_until(s, |s| {
        s.turn.step == Step::End && (s.pending.is_some() || s.priority.is_some())
    })
}

/// Runs to the damage step's triggers (or its priority), nobody blocking.
fn to_damage(s: &GameState) -> GameState {
    advance_until(s, |s| {
        s.turn.step == Step::CombatDamage && (s.pending.is_some() || s.priority.is_some())
    })
}

/// The permanents `player` controls with this name, a token's without its
/// " Token" (rule 111.4).
fn named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player)
        .filter(|o| {
            s.characteristics(o.id)
                .unwrap()
                .name
                .trim_end_matches(" Token")
                == name
        })
        .map(|o| o.id)
        .collect()
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// A `{0}` instant that does `effect` to its one creature target, if
/// `creature`, or without a target.
fn instant(name: &str, creature: bool, effect: Effect) -> CardDefinition {
    let targets = if creature {
        vec![TargetSpec::creature()]
    } else {
        vec![]
    };
    CardDefinition::instant(OracleId::new(name), name, "{0}").spell(targets, effect)
}

/// Its one target is destroyed.
fn kill() -> CardDefinition {
    instant("kill", true, Effect::Destroy(Objects::Target(0)))
}

/// Exiles every graveyard.
fn purge() -> CardDefinition {
    let cards = ObjectFilter::card_in_graveyard();
    instant("purge", false, Effect::exile(Objects::Matching(cards)))
}

/// A `{0}` instant that does `effect` to its one target spell.
fn to_a_spell(name: &str, effect: Effect) -> CardDefinition {
    let targets = vec![TargetSpec::object(ObjectFilter::spell())];
    CardDefinition::instant(OracleId::new(name), name, "{0}").spell(targets, effect)
}

fn counter_it() -> CardDefinition {
    let effect = Effect::Counter {
        target: Objects::Target(0),
        exile_instead: None,
    };
    to_a_spell("counter", effect)
}

/// P0 casts a `{0}` card from hand, leaving it on the stack.
fn respond(s: &GameState, name: &str, target: ObjectId) -> GameState {
    let card = OracleId::new(name);
    cast(s, P0, &card, at(target), Payment::default())
}

/// Casts a `{0}` card from P0's hand and resolves it.
fn zero(s: &GameState, name: &str, targets: Vec<Target>) -> GameState {
    play(s, P0, &OracleId::new(name), targets)
}

fn charge() -> CounterKind {
    CounterKind::Named("charge".into())
}

fn at(id: ObjectId) -> Vec<Target> {
    vec![Target::Object(id)]
}

fn yard(s: &GameState, player: PlayerId, card: &OracleId) -> ObjectId {
    s.find_in_graveyard(player, card)
        .unwrap_or_else(|| panic!("{card} isn't in the graveyard"))
}

// ----- Aerith, Last Ancient ----------------------------------------------------

/// "At the beginning of your end step, if you gained life this turn, return
/// target creature card from your graveyard to your hand. If you gained 7 or
/// more life this turn, return that card to the battlefield instead."
#[test]
fn aerith_returns_a_creature_card_by_the_life_gained() {
    for (gained, more) in [(1, 0), (6, 0), (7, 0), (5, 2)] {
        let s = Scenario::new()
            .battlefield(P0, &[AERITH_LAST_ANCIENT])
            .graveyard(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
            .graveyard(P1, &[BEAR_CUB])
            .card_in_hand(P0, instant("gain", false, Effect::gain_life(gained)))
            .card_in_hand(P0, instant("more", false, Effect::gain_life(more)))
            .build();
        let s = to_end(&zero(&s, "gain", vec![]));
        let bears = yard(&s, P0, &GRIZZLY_BEARS);
        for wrong in [yard(&s, P0, &LIGHTNING_BOLT), yard(&s, P1, &BEAR_CUB)] {
            let action = GameAction::ChooseTargets {
                player: P0,
                targets: at(wrong),
            };
            assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
        }
        let s = choose_targets(&s, P0, at(bears));
        // Its ruling: life gained in response counts for the 7.
        let s = if more > 0 {
            zero(&s, "more", vec![])
        } else {
            s
        };
        let s = resolve_top(&s);
        let back = s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some();
        assert_eq!(back, gained + more >= 7, "{gained} + {more}");
        assert_eq!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some(), !back);
    }
}

#[test]
fn aerith_does_not_trigger_without_life_gained() {
    let s = Scenario::new()
        .battlefield(P0, &[AERITH_LAST_ANCIENT])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .build();
    let s = to_end(&s);
    assert!(s.stack.is_empty() && s.pending.is_none());
}

// ----- Amarant Coral -----------------------------------------------------------

/// "Amarant Coral attacks each combat if able." "Whenever Amarant Coral deals
/// combat damage to an opponent, it deals that much damage to each other
/// opponent": there's no other opponent, so only the 5 combat damage.
#[test]
fn amarant_must_attack_and_hits_nobody_else() {
    let s = Scenario::new().battlefield(P0, &[AMARANT_CORAL]).build();
    let amarant = bf(&s, P0, &AMARANT_CORAL);
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[], P1).is_err());
    let s = to_damage(&attack(&s, P0, &[amarant], P1));
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 15));
}

#[test]
fn amarant_tapped_need_not_attack() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[AMARANT_CORAL])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 20);
}

// ----- Ardbert, Warrior of Darkness --------------------------------------------

/// A white spell gives each legendary creature you control a +1/+1 counter
/// and vigilance, a black one a counter and menace, a spell that's both does
/// both, and one that's neither nothing.
#[test]
fn ardbert_answers_white_and_black_spells() {
    let cases: [(OracleId, u32, bool, bool); 4] = [
        (SAVANNAH_LIONS, 1, true, false),
        (DARK_RITUAL, 1, false, true),
        (AERITH_LAST_ANCIENT, 1, true, false),
        (GRIZZLY_BEARS, 0, false, false),
    ];
    for (spell, counters, vigilance, menace) in cases {
        let s = Scenario::new()
            .battlefield(
                P0,
                &[ARDBERT_WARRIOR_OF_DARKNESS, KRILE_BALDESION, BEAR_CUB],
            )
            .battlefield(P1, &[LYSE_HEXT])
            .hand(P0, std::slice::from_ref(&spell));
        let s = plenty(s, P0).build();
        let mut s = cast(&s, P0, &spell, vec![], Payment::from_pool());
        // Each ability resolves before the spell that triggered it.
        while s.stack.len() > 1 {
            s = resolve_top(&s);
        }
        for legend in [ARDBERT_WARRIOR_OF_DARKNESS, KRILE_BALDESION] {
            let id = bf(&s, P0, &legend);
            assert_eq!(plus(&s, id), counters, "{spell}");
            assert_eq!(s.has_keyword(id, Keyword::Vigilance), vigilance);
            assert_eq!(s.has_keyword(id, Keyword::Menace), menace);
        }
        assert_eq!(plus(&s, bf(&s, P0, &BEAR_CUB)), 0, "not legendary");
        assert_eq!(plus(&s, bf(&s, P1, &LYSE_HEXT)), 0, "not yours");
    }
}

/// A spell that's both white and black triggers both abilities; the
/// keywords end with the turn, the counters stay.
#[test]
fn ardbert_triggers_twice_for_a_white_and_black_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[ARDBERT_WARRIOR_OF_DARKNESS])
        .hand(P0, &[PAPALYMO_TOTOLYMO])
        .unknown_library(P1, 3);
    let s = plenty(s, P0).build();
    let s = cast(&s, P0, &PAPALYMO_TOTOLYMO, vec![], Payment::from_pool());
    let s = resolve_top(&resolve_top(&s));
    let ardbert = bf(&s, P0, &ARDBERT_WARRIOR_OF_DARKNESS);
    assert_eq!(plus(&s, ardbert), 2);
    assert!(s.has_keyword(ardbert, Keyword::Vigilance) && s.has_keyword(ardbert, Keyword::Menace));
    let s = advance_until(&s, |s| s.turn.number == 2 && s.priority.is_some());
    assert_eq!(plus(&s, ardbert), 2);
    assert!(
        !s.has_keyword(ardbert, Keyword::Vigilance) && !s.has_keyword(ardbert, Keyword::Menace)
    );
}

// ----- Banon, the Returners' Leader --------------------------------------------

/// "Once during each of your turns, you may cast a creature spell from among
/// cards in your graveyard that were put there from anywhere other than the
/// battlefield this turn."
#[test]
fn banon_casts_one_creature_spell_put_there_this_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[BANON_THE_RETURNERS_LEADER, SAVANNAH_LIONS])
        .graveyard(P0, &[HILL_GIANT])
        .graveyard_this_turn(P0, &[GRIZZLY_BEARS, BEAR_CUB, SHOCK])
        .hand(P0, &[SHOCK]);
    let s = plenty(s, P0).build();
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let s = play(&s, P0, &SHOCK, at(lions));
    let from_yard = |s: &GameState, card: &OracleId, targets: Vec<Target>| {
        cast_from(s, P0, yard(s, P0, card), targets, Payment::from_pool())
    };
    assert!(
        from_yard(&s, &HILL_GIANT, vec![]).is_err(),
        "there before this turn"
    );
    assert!(
        from_yard(&s, &SAVANNAH_LIONS, vec![]).is_err(),
        "from the battlefield"
    );
    assert!(
        from_yard(&s, &SHOCK, vec![Target::Player(P1)]).is_err(),
        "not a creature"
    );
    let s = resolve_top(&from_yard(&s, &GRIZZLY_BEARS, vec![]).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(from_yard(&s, &BEAR_CUB, vec![]).is_err(), "once each turn");
}

/// "A creature spell": an adventurer card can't be cast as its Adventure
/// (716.3), an instant or sorcery spell.
#[test]
fn banon_casts_no_adventure() {
    let s = Scenario::new()
        .battlefield(P0, &[BANON_THE_RETURNERS_LEADER])
        .graveyard_this_turn(P0, &[BONECRUSHER_GIANT_STOMP]);
    let s = plenty(s, P0).build();
    let giant = yard(&s, P0, &BONECRUSHER_GIANT_STOMP);
    let me = vec![Target::Player(P1)];
    assert!(cast_adventure(&s, P0, giant, me, Payment::from_pool()).is_err());
    assert!(cast_from(&s, P0, giant, vec![], Payment::from_pool()).is_ok());
}

/// A countered creature spell and a discarded card came from elsewhere than
/// the battlefield; on the opponent's turn there's no permission.
#[test]
fn banon_only_on_your_turn() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .battlefield(P0, &[BANON_THE_RETURNERS_LEADER, LEYLINE_OF_ANTICIPATION])
        .graveyard_this_turn(P0, &[GRIZZLY_BEARS]);
    let s = act(&plenty(s, P0).build(), GameAction::pass(P1));
    let bears = yard(&s, P0, &GRIZZLY_BEARS);
    assert!(cast_from(&s, P0, bears, vec![], Payment::from_pool()).is_err());

    let s = Scenario::new()
        .battlefield(P0, &[BANON_THE_RETURNERS_LEADER])
        .hand(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[COUNTERSPELL]);
    let s = plenty(s, P0).build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let s = act(&s, GameAction::pass(P0));
    let lands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P1)
        .map(|o| o.id)
        .collect();
    let spell = spell_at(&s, 0);
    let s = resolve_top(&cast(
        &s,
        P1,
        &COUNTERSPELL,
        at(spell),
        Payment::tap(&lands),
    ));
    let bears = yard(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast_from(&s, P0, bears, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// "Whenever you attack, you may pay {1} and discard a card. If you do, draw
/// a card."
#[test]
fn banon_rummages_when_you_attack() {
    for pays in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[BANON_THE_RETURNERS_LEADER, BEAR_CUB, FOREST])
            .hand(P0, &[SHOCK])
            .library(P0, &[ISLAND, MOUNTAIN])
            .build();
        let cub = bf(&s, P0, &BEAR_CUB);
        let s = attack(&to_declare_attackers(&s), P0, &[cub], P1);
        assert_eq!(s.stack.len(), 1);
        let s = resolve_top(&s);
        let shock = s.find_in_hand(P0, &SHOCK).unwrap();
        let payment = Payment {
            additional: vec![AdditionalCost::Discard(shock)],
            ..Payment::tap(&[bf(&s, P0, &FOREST)])
        };
        let s = pay(&s, P0, pays.then_some(payment));
        assert_eq!(s.find_in_hand(P0, &ISLAND).is_some(), pays);
        assert_eq!(s.find_in_hand(P0, &SHOCK).is_some(), !pays);
    }
}

/// "Put there from anywhere other than the battlefield": from the stack too.
#[test]
fn banon_casts_a_creature_spell_countered_this_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[BANON_THE_RETURNERS_LEADER])
        .hand(P0, &[GRIZZLY_BEARS])
        .card_in_hand(P0, counter_it());
    let s = plenty(s, P0).build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let spell = s.stack[0].source_object();
    let s = resolve_top(&respond(&s, "counter", spell));
    let bears = yard(&s, P0, &GRIZZLY_BEARS);
    assert!(cast_from(&s, P0, bears, vec![], Payment::from_pool()).is_ok());
}

// ----- Barret, Avalanche Leader ------------------------------------------------

/// "Whenever an Equipment you control enters, create a 2/2 red Rebel creature
/// token." Then "attach up to one target Equipment you control to target
/// Rebel you control."
#[test]
fn barret_makes_rebels_and_arms_them() {
    let s = Scenario::new()
        .battlefield(P0, &[BARRET_AVALANCHE_LEADER, BEAR_CUB])
        .hand(P0, &[BONESPLITTER, MIND_STONE]);
    let s = plenty(s, P0).build();
    let s = resolve_stack(&play(&s, P0, &MIND_STONE, vec![]));
    assert!(named(&s, P0, "Rebel").is_empty(), "not an Equipment");
    let s = resolve_stack(&play(&s, P0, &BONESPLITTER, vec![]));
    let rebel = named(&s, P0, "Rebel")[0];
    assert_eq!(pt(&s, rebel), (2, 2));
    let s = to_combat(&s);
    let (equipment, cub) = (bf(&s, P0, &BONESPLITTER), bf(&s, P0, &BEAR_CUB));
    let wrong = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(equipment), Target::Object(cub)],
    };
    assert!(apply(&s, wrong, &ApplyFlags::NONE).is_err(), "not a Rebel");
    let armed = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Object(equipment), Target::Object(rebel)],
    ));
    assert_eq!(pt(&armed, rebel), (4, 2));
    // "Up to one": Barret, a Rebel, with no Equipment.
    let barret = bf(&s, P0, &BARRET_AVALANCHE_LEADER);
    let none = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Unchosen, Target::Object(barret)],
    ));
    assert_eq!(none.object(equipment).unwrap().attached_to, None);
}

/// Its ruling: an Equipment can't be sent to a Rebel it can't be attached to
/// (here, one that isn't a creature).
#[test]
fn barret_arms_no_rebel_that_cant_be_equipped() {
    let flag = CardDefinition::artifact(OracleId::new("rebel flag"), "Rebel Flag", "{1}")
        .with_subtypes(&["Rebel"]);
    let s = Scenario::new()
        .battlefield(P0, &[BARRET_AVALANCHE_LEADER, BONESPLITTER])
        .permanent(P0, flag)
        .build();
    let s = to_combat(&s);
    let axe = Target::Object(bf(&s, P0, &BONESPLITTER));
    let flag = Target::Object(named(&s, P0, "Rebel Flag")[0]);
    let action = GameAction::ChooseTargets {
        player: P0,
        targets: vec![axe, flag],
    };
    assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
}

// ----- Celes, Rune Knight ------------------------------------------------------

/// "When Celes enters, discard any number of cards, then draw that many cards
/// plus one": discarding none still draws one.
#[test]
fn celes_discards_any_number_and_draws_one_more() {
    for discards in [0usize, 2] {
        let s = Scenario::new()
            .hand(P0, &[CELES_RUNE_KNIGHT, SHOCK, FOREST])
            .library(P0, &[ISLAND; 5]);
        let s = plenty(s, P0).build();
        let s = resolve_top(&play(&s, P0, &CELES_RUNE_KNIGHT, vec![]));
        let cards = s.player(P0).hand.iter().copied().take(discards).collect();
        let s = choose(&s, P0, cards);
        assert_eq!(s.player(P0).graveyard.len(), discards);
        assert_eq!(s.player(P0).hand.len(), 2 - discards + discards + 1);
    }
}

/// "Whenever one or more other creatures you control enter, if one or more of
/// them entered from a graveyard or was cast from a graveyard, put a +1/+1
/// counter on each creature you control."
#[test]
fn celes_counts_creatures_from_graveyards() {
    let base = || {
        plenty(
            Scenario::new()
                .battlefield(P0, &[CELES_RUNE_KNIGHT, BEAR_CUB, ZOMBIE_GOLIATH])
                .battlefield(P1, &[HILL_GIANT])
                .graveyard(P0, &[GRIZZLY_BEARS, GRAVECRAWLER])
                .graveyard(P1, &[SAVANNAH_LIONS])
                .hand(P0, &[REANIMATE, SILVERCOAT_LION]),
            P0,
        )
        .build()
    };
    let counters = |s: &GameState| {
        assert_eq!(plus(s, bf(s, P1, &HILL_GIANT)), 0);
        [CELES_RUNE_KNIGHT, BEAR_CUB].map(|c| plus(s, bf(s, P0, &c)))
    };
    // From your hand: nothing.
    let s = base();
    let s = resolve_stack(&play(&s, P0, &SILVERCOAT_LION, vec![]));
    assert_eq!(counters(&s), [0, 0]);
    // Put onto the battlefield from a graveyard, yours or another's.
    for (owner, card) in [(P0, GRIZZLY_BEARS), (P1, SAVANNAH_LIONS)] {
        let s = base();
        let target = yard(&s, owner, &card);
        let s = play(&s, P0, &REANIMATE, at(target));
        assert_eq!(s.stack.len(), 1, "once");
        let s = resolve_stack(&s);
        assert_eq!(counters(&s), [1, 1]);
        assert_eq!(plus(&s, bf(&s, P0, &card)), 1, "itself too");
    }
    // Cast from a graveyard.
    let s = base();
    let crawler = yard(&s, P0, &GRAVECRAWLER);
    let s = cast_from(&s, P0, crawler, vec![], Payment::from_pool()).unwrap();
    let s = resolve_stack(&s);
    assert_eq!(counters(&s), [1, 1]);
}

/// Several creatures entering together, one of them from a graveyard,
/// trigger it once.
#[test]
fn celes_triggers_once_for_a_group() {
    let all = Effect::PutOntoBattlefield {
        what: Objects::Matching(ObjectFilter::card_in_graveyard().with_type(CardType::Creature)),
        owner_controls: false,
        under: Some(PlayerRef::Controller),
        attached_to: None,
        tapped: false,
        counters: vec![],
    };
    let s = Scenario::new()
        .battlefield(P0, &[CELES_RUNE_KNIGHT])
        .graveyard(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .card_in_hand(P0, instant("rise", false, all))
        .build();
    let s = resolve_stack(&zero(&s, "rise", vec![]));
    for card in [CELES_RUNE_KNIGHT, GRIZZLY_BEARS, BEAR_CUB] {
        assert_eq!(plus(&s, bf(&s, P0, &card)), 1);
    }
}

/// Celes herself entering from a graveyard isn't an "other" creature.
#[test]
fn celes_does_not_count_herself() {
    let s = Scenario::new()
        .graveyard(P0, &[CELES_RUNE_KNIGHT])
        .hand(P0, &[REANIMATE])
        .library(P0, &[ISLAND; 3]);
    let s = plenty(s, P0).build();
    let celes = yard(&s, P0, &CELES_RUNE_KNIGHT);
    let s = play(&s, P0, &REANIMATE, at(celes));
    assert_eq!(s.stack.len(), 1, "only the discard");
    let s = resolve_stack(&s);
    assert_eq!(plus(&s, bf(&s, P0, &CELES_RUNE_KNIGHT)), 0);
}

/// A copy of a creature spell cast from a graveyard wasn't cast itself (rule
/// 707.10).
#[test]
fn celes_does_not_count_a_copy_of_a_spell_cast_from_a_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[CELES_RUNE_KNIGHT, ZOMBIE_GOLIATH])
        .graveyard(P0, &[GRAVECRAWLER])
        .card_in_hand(P0, to_a_spell("copy", Effect::copy_spell(0)));
    let s = plenty(s, P0).build();
    let crawler = yard(&s, P0, &GRAVECRAWLER);
    let s = cast_from(&s, P0, crawler, vec![], Payment::from_pool()).unwrap();
    let spell = s.stack[0].source_object();
    let s = resolve_top(&resolve_top(&respond(&s, "copy", spell)));
    assert_eq!(s.find_all_on_battlefield(P0, &GRAVECRAWLER).len(), 1);
    assert_eq!(s.stack.len(), 1, "the original spell alone");
    let s = resolve_stack(&s);
    assert_eq!(plus(&s, bf(&s, P0, &CELES_RUNE_KNIGHT)), 1);
}

// ----- Cloud, Ex-SOLDIER -------------------------------------------------------

/// "When Cloud enters, attach up to one target Equipment you control to it."
#[test]
fn cloud_picks_up_an_equipment_as_he_enters() {
    for takes in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .attached(P0, &BONESPLITTER, P0, &BEAR_CUB)
            .hand(P0, &[CLOUD_EX_SOLDIER]);
        let s = play(&plenty(s, P0).build(), P0, &CLOUD_EX_SOLDIER, vec![]);
        let equipment = bf(&s, P0, &BONESPLITTER);
        let targets = if takes { at(equipment) } else { vec![] };
        let s = resolve_top(&choose_targets(&s, P0, targets));
        let cloud = bf(&s, P0, &CLOUD_EX_SOLDIER);
        assert_eq!(pt(&s, cloud), if takes { (6, 4) } else { (4, 4) });
        assert!(s.has_keyword(cloud, Keyword::Haste));
    }
}

/// "Whenever Cloud attacks, draw a card for each equipped attacking creature
/// you control. Then if Cloud has power 7 or greater, create two Treasure
/// tokens."
#[test]
fn cloud_draws_for_equipped_attackers() {
    for (big, treasures) in [(false, 0), (true, 2)] {
        // Cloud 6/4 with the axe, or 7/5 with the Morningstar (+2/+2) and
        // one +1/+1 counter.
        let s = Scenario::new()
            .battlefield(P0, &[CLOUD_EX_SOLDIER, BEAR_CUB, GRIZZLY_BEARS, HILL_GIANT])
            .attached(P0, &VULSHOK_MORNINGSTAR, P0, &CLOUD_EX_SOLDIER)
            .attached(P0, &BONESPLITTER, P0, &BEAR_CUB)
            .attached(P0, &SHORT_SWORD, P0, &HILL_GIANT)
            .counters(
                P0,
                &CLOUD_EX_SOLDIER,
                CounterKind::PlusOnePlusOne,
                big as u32,
            )
            .library(P0, &[ISLAND; 6])
            .build();
        let attackers = [CLOUD_EX_SOLDIER, BEAR_CUB, GRIZZLY_BEARS].map(|c| bf(&s, P0, &c));
        let s = attack(&to_declare_attackers(&s), P0, &attackers, P1);
        let s = resolve_top(&s);
        assert_eq!(
            s.player(P0).hand.len(),
            2,
            "Cloud and the Cub, not the Giant at home"
        );
        assert_eq!(named(&s, P0, "Treasure").len(), treasures);
    }
}

/// "If Cloud has power 7 or greater": as he last was, if he's gone (rule
/// 608.2h).
#[test]
fn cloud_makes_treasures_from_the_grave() {
    let s = Scenario::new()
        .battlefield(P0, &[CLOUD_EX_SOLDIER])
        .counters(P0, &CLOUD_EX_SOLDIER, CounterKind::PlusOnePlusOne, 3)
        .card_in_hand(P0, kill())
        .build();
    let cloud = bf(&s, P0, &CLOUD_EX_SOLDIER);
    let s = attack(&to_declare_attackers(&s), P0, &[cloud], P1);
    let s = resolve_stack(&zero(&s, "kill", at(cloud)));
    assert_eq!(named(&s, P0, "Treasure").len(), 2);
}

// ----- Edea, Possessed Sorceress -----------------------------------------------

/// "Gain control of target creature an opponent controls until end of turn.
/// Untap that creature. It gains haste until end of turn." Then, when it
/// dies, it returns "under its owner's control and you draw a card".
#[test]
fn edea_borrows_a_creature_and_draws_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[EDEA_POSSESSED_SORCERESS, HILL_GIANT])
        .battlefield_tapped(P1, &[BEAR_CUB])
        .library(P0, &[ISLAND; 3])
        .unknown_library(P1, 3)
        .card_in_hand(
            P0,
            instant("kill", true, Effect::Destroy(Objects::Target(0))),
        )
        .card_in_hand(
            P0,
            instant("slay", true, Effect::Destroy(Objects::Target(0))),
        )
        .build();
    let s = to_combat(&s);
    let (cub, giant) = (bf(&s, P1, &BEAR_CUB), bf(&s, P0, &HILL_GIANT));
    let own = GameAction::ChooseTargets {
        player: P0,
        targets: at(giant),
    };
    assert!(apply(&s, own, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&choose_targets(&s, P0, at(cub)));
    assert_eq!(bf(&s, P0, &BEAR_CUB), cub);
    assert!(!s.object(cub).unwrap().tapped && s.has_keyword(cub, Keyword::Haste));
    // Your own creature dying does nothing.
    let s = zero(&s, "kill", at(giant));
    assert!(s.stack.is_empty());
    let dead = resolve_top(&zero(&s, "slay", at(cub)));
    assert!(dead.find_on_battlefield(P1, &BEAR_CUB).is_some());
    assert_eq!(dead.player(P0).hand.len(), 1);
    // Left alone, it goes back at end of turn.
    let s = advance_until(&s, |s| s.turn.number == 2 && s.priority.is_some());
    assert_eq!(bf(&s, P1, &BEAR_CUB), cub);
}

/// "Return it": not once it left the graveyard (rule 400.7), and a token
/// can't return (111.8). You draw all the same.
#[test]
fn edea_draws_though_nothing_returns() {
    let mut token = CardDefinition::creature(OracleId::new("bird"), "Bird", "", &["Bird"], 1, 1);
    token.is_token = true;
    for borrowed in ["Bear Cub", "Bird"] {
        let s = Scenario::new()
            .battlefield(P0, &[EDEA_POSSESSED_SORCERESS])
            .battlefield(P1, &[BEAR_CUB])
            .permanent(P1, token.clone())
            .library(P0, &[ISLAND; 3])
            .card_in_hand(P0, kill())
            .card_in_hand(P0, purge())
            .build();
        let it = named(&s, P1, borrowed)[0];
        let s = resolve_top(&choose_targets(&to_combat(&s), P0, at(it)));
        assert_eq!(s.object(it).unwrap().controller, P0);
        let s = zero(&s, "kill", at(it));
        let s = resolve_stack(&zero(&s, "purge", vec![]));
        assert_eq!(s.player(P0).hand.len(), 1);
        assert!(named(&s, P1, borrowed).is_empty() && named(&s, P0, borrowed).is_empty());
    }
}

// ----- Edgar, Master Machinist -------------------------------------------------

/// "Once during each of your turns, you may cast an artifact spell from your
/// graveyard. If you cast a spell this way, that artifact enters tapped."
#[test]
fn edgar_casts_an_artifact_from_the_graveyard_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[EDGAR_MASTER_MACHINIST])
        .graveyard(P0, &[MIND_STONE, MEMNITE, GRIZZLY_BEARS])
        .hand(P0, &[ORNITHOPTER]);
    let s = plenty(s, P0).build();
    let from_yard = |s: &GameState, card: &OracleId| {
        cast_from(s, P0, yard(s, P0, card), vec![], Payment::from_pool())
    };
    assert!(from_yard(&s, &GRIZZLY_BEARS).is_err());
    // One cast from hand enters untapped and doesn't use it up.
    let s = play(&s, P0, &ORNITHOPTER, vec![]);
    assert!(!s.object(bf(&s, P0, &ORNITHOPTER)).unwrap().tapped);
    let s = resolve_top(&from_yard(&s, &MIND_STONE).unwrap());
    assert!(s.object(bf(&s, P0, &MIND_STONE)).unwrap().tapped);
    assert!(from_yard(&s, &MEMNITE).is_err(), "once each turn");
}

/// Its ruling: the spell resolves normally, entering tapped, though Edgar has
/// left.
#[test]
fn edgar_need_not_stay_for_the_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[EDGAR_MASTER_MACHINIST])
        .graveyard(P0, &[MIND_STONE])
        .card_in_hand(
            P0,
            instant("kill", true, Effect::Destroy(Objects::Target(0))),
        );
    let s = plenty(s, P0).build();
    let stone = yard(&s, P0, &MIND_STONE);
    let s = cast_from(&s, P0, stone, vec![], Payment::from_pool()).unwrap();
    let s = zero(&s, "kill", at(bf(&s, P0, &EDGAR_MASTER_MACHINIST)));
    let s = resolve_top(&s);
    assert!(s.object(bf(&s, P0, &MIND_STONE)).unwrap().tapped);
}

/// "It gets +X/+0 until end of turn, where X is the greatest mana value among
/// artifacts you control": yours only, 0 with none.
#[test]
fn edgar_grows_with_the_greatest_artifact() {
    for (mine, power) in [(vec![MEMNITE, MIND_STONE], 4), (vec![], 2)] {
        let s = Scenario::new()
            .battlefield(P0, &[EDGAR_MASTER_MACHINIST])
            .battlefield(P0, &mine)
            .battlefield(P1, &[ARGENTUM_ARMOR])
            .build();
        let edgar = bf(&s, P0, &EDGAR_MASTER_MACHINIST);
        let s = resolve_top(&attack(&to_declare_attackers(&s), P0, &[edgar], P1));
        assert_eq!(pt(&s, edgar), (power, 4));
    }
}

// ----- Emet-Selch of the Third Seat --------------------------------------------

/// The generic and coloured mana P0 pays for `spell` cast from `card`.
fn lands_needed(s: &GameState, card: ObjectId, targets: Vec<Target>, flashback: bool) -> usize {
    let lands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && !o.tapped && o.card.types.contains(&CardType::Land))
        .map(|o| o.id)
        .collect();
    (0..=lands.len())
        .find(|n| {
            let payment = Payment {
                alternative: flashback.then_some(AlternativeCost::Flashback),
                ..Payment::tap(&lands[..*n])
            };
            cast_from(s, P0, card, targets.clone(), payment).is_ok()
        })
        .expect("can't be paid for")
}

/// "Spells you cast from your graveyard cost {2} less to cast": flashback
/// {2}{U} costs {U}; a spell from hand costs what it says.
#[test]
fn emet_selch_makes_graveyard_spells_cheaper() {
    let s = Scenario::new()
        .battlefield(P0, &[EMET_SELCH_OF_THE_THIRD_SEAT])
        .battlefield(P0, &[ISLAND; 5])
        .graveyard(P0, &[THINK_TWICE])
        .hand(P0, &[THINK_TWICE])
        .library(P0, &[ISLAND; 5])
        .build();
    let (flashed, held) = (
        yard(&s, P0, &THINK_TWICE),
        s.find_in_hand(P0, &THINK_TWICE).unwrap(),
    );
    assert_eq!(lands_needed(&s, flashed, vec![], true), 1);
    assert_eq!(lands_needed(&s, held, vec![], false), 2);
}

/// "Whenever one or more opponents lose life, you may cast target instant or
/// sorcery card from your graveyard. If that spell would be put into your
/// graveyard, exile it instead. Do this only once each turn."
#[test]
fn emet_selch_recasts_a_spell_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[EMET_SELCH_OF_THE_THIRD_SEAT])
        .graveyard(P0, &[LAVA_AXE, GRIZZLY_BEARS])
        .hand(P0, &[SHOCK, SHOCK, SHOCK])
        .mana(P0, ManaType::Red, 6)
        .build();
    let me = vec![Target::Player(P1)];
    // Declining doesn't use it up.
    let s = play(&s, P0, &SHOCK, me.clone());
    let bears = yard(&s, P0, &GRIZZLY_BEARS);
    let wrong = GameAction::ChooseTargets {
        player: P0,
        targets: at(bears),
    };
    assert!(apply(&s, wrong, &ApplyFlags::NONE).is_err());
    let axe = yard(&s, P0, &LAVA_AXE);
    let s = resolve_top(&choose_targets(&s, P0, at(axe)));
    let s = option(&s, P0, 0);
    assert_eq!(yard(&s, P0, &LAVA_AXE), axe);
    // {4}{R} for {2}{R}, a sorcery while the ability resolves.
    let s = play(&s, P0, &SHOCK, me.clone());
    let s = resolve_top(&choose_targets(&s, P0, at(axe)));
    let s = cast_from(&s, P0, axe, me.clone(), Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 1);
    let s = resolve_stack(&s);
    assert_eq!(s.player(P1).life, 20 - 2 - 2 - 5);
    exiled(&s, &LAVA_AXE);
    // Done this turn: no more.
    let s = play(&s, P0, &SHOCK, me);
    assert!(s.pending.is_none() && s.stack.is_empty());
}

/// Life lost at the same time triggers it once, and your own not at all.
#[test]
fn emet_selch_triggers_once_for_simultaneous_loss() {
    let s = Scenario::new()
        .battlefield(P0, &[EMET_SELCH_OF_THE_THIRD_SEAT, GRIZZLY_BEARS, BEAR_CUB])
        .graveyard(P0, &[SHOCK])
        .card_in_hand(
            P0,
            instant(
                "ouch",
                false,
                Effect::LoseLife {
                    player: PlayerRef::Controller,
                    amount: 1.into(),
                },
            ),
        )
        .build();
    let s = zero(&s, "ouch", vec![]);
    assert!(s.pending.is_none() && s.stack.is_empty(), "your own loss");
    let attackers = [GRIZZLY_BEARS, BEAR_CUB].map(|c| bf(&s, P0, &c));
    let s = to_damage(&attack(&to_declare_attackers(&s), P0, &attackers, P1));
    let shock = yard(&s, P0, &SHOCK);
    let s = choose_targets(&s, P0, at(shock));
    assert!(s.pending.is_none());
    assert_eq!(s.stack.len(), 1);
}

/// P0's Locke has milled `theirs` from P1's library, with `card` and five
/// Mountains on the battlefield.
fn may_cast_from_their_graveyard(card: &OracleId, theirs: OracleId) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[LOCKE_TREASURE_HUNTER, VEDALKEN_ORRERY])
        .battlefield(P0, std::slice::from_ref(card))
        .battlefield(P0, &[MOUNTAIN; 5])
        .library(P0, &[ISLAND, ISLAND])
        .library(P1, &[theirs, ISLAND])
        .build();
    let locke = bf(&s, P0, &LOCKE_TREASURE_HUNTER);
    resolve_top(&attack(&to_declare_attackers(&s), P0, &[locke], P1))
}

/// "Spells you cast from *your* graveyard": not those you cast from the
/// opponent's, for Emet-Selch and every older card that says it.
#[test]
fn emet_selch_and_others_ignore_the_opponents_graveyard() {
    for cheaper in [
        EMET_SELCH_OF_THE_THIRD_SEAT,
        PATRICIAN_GEIST,
        GRAVEBREAKER_LAMIA,
        DOC_AURLOCK_GRIZZLED_GENIUS,
        NORMAN_OSBORN_GREEN_GOBLIN,
    ] {
        let s = may_cast_from_their_graveyard(&cheaper, HILL_GIANT);
        let giant = yard(&s, P1, &HILL_GIANT);
        assert_eq!(lands_needed(&s, giant, vec![], false), 4, "{cheaper}");
    }
    for triggers in [
        BURNING_VENGEANCE,
        SECRETS_OF_THE_DEAD,
        OMINOUS_ROOST,
        DEVOTED_GRAFKEEPER_DEPARTED_SOULKEEPER,
    ] {
        let s = may_cast_from_their_graveyard(&triggers, SHOCK);
        let shock = yard(&s, P1, &SHOCK);
        let pay = Payment::tap(&named(&s, P0, "Mountain")[..1]);
        let s = cast_from(&s, P0, shock, vec![Target::Player(P1)], pay).unwrap();
        assert!(s.pending.is_none() && s.stack.len() == 1, "{triggers}");
    }
}

// ----- Estinien Varlineau ------------------------------------------------------

/// "Put a +1/+1 counter on Estinien Varlineau. It gains flying until end of
/// turn", for a noncreature spell only.
#[test]
fn estinien_jumps_for_noncreature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[ESTINIEN_VARLINEAU])
        .hand(P0, &[MIND_STONE, GRIZZLY_BEARS]);
    let s = plenty(s, P0).build();
    let estinien = bf(&s, P0, &ESTINIEN_VARLINEAU);
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let s = cast(&s, P0, &MIND_STONE, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1, "before the spell");
    assert_eq!(pt(&s, estinien), (4, 4));
    assert!(s.has_keyword(estinien, Keyword::Flying));
}

/// "You draw X cards and lose X life, where X is the number of your opponents
/// who were dealt combat damage by Estinien Varlineau or a Dragon this turn":
/// one opponent, however many of them hit.
#[test]
fn estinien_draws_for_the_opponent_struck() {
    let cases: [(&[OracleId], usize); 4] = [
        (&[ESTINIEN_VARLINEAU], 1),
        (&[SHIVAN_DRAGON], 1),
        (&[ESTINIEN_VARLINEAU, SHIVAN_DRAGON], 1),
        (&[BEAR_CUB], 0),
    ];
    for (attackers, x) in cases {
        let s = Scenario::new()
            .battlefield(P0, &[ESTINIEN_VARLINEAU, SHIVAN_DRAGON, BEAR_CUB])
            .library(P0, &[ISLAND; 3])
            .build();
        let ids: Vec<ObjectId> = attackers.iter().map(|c| bf(&s, P0, c)).collect();
        let s = attack(&to_declare_attackers(&s), P0, &ids, P1);
        let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
        assert_eq!(s.stack.len(), 1);
        let s = resolve_top(&s);
        assert_eq!(s.player(P0).hand.len(), x);
        assert_eq!(s.player(P0).life, 20 - x as i32);
    }
}

/// "Your second main phase": not a third one (505.1a). A Dragon that dealt its
/// damage counts though it's gone.
#[test]
fn estinien_counts_a_dead_dragon_and_waits_for_no_third_main_phase() {
    let kill = instant("kill", true, Effect::Destroy(Objects::Target(0)));
    let s = Scenario::new()
        .battlefield(P0, &[ESTINIEN_VARLINEAU, SHIVAN_DRAGON])
        .library(P0, &[ISLAND; 3])
        .card_in_hand(P0, kill)
        .hand(P0, &[SEIZE_THE_DAY])
        .battlefield(P0, &[MOUNTAIN; 4])
        .build();
    let dragon = bf(&s, P0, &SHIVAN_DRAGON);
    let s = to_damage(&attack(&to_declare_attackers(&s), P0, &[dragon], P1));
    let s = resolve_stack(&zero(&s, "kill", at(dragon)));
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 19);
    let lands = Payment::tap(&named(&s, P0, "Mountain"));
    let estinien = bf(&s, P0, &ESTINIEN_VARLINEAU);
    let s = resolve_stack(&cast(&s, P0, &SEIZE_THE_DAY, at(estinien), lands));
    let s = to_declare_attackers(&s);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(s.stack.is_empty());
}

/// Noncombat damage by a Dragon, and combat damage by it to a creature, don't
/// count.
#[test]
fn estinien_counts_combat_damage_to_players_only() {
    let hit = Effect::DealDamage {
        from: Objects::Target(0),
        to: DamageTo::Players(PlayerRef::EachOpponent),
        amount: 1.into(),
    };
    let s = Scenario::new()
        .battlefield(P0, &[ESTINIEN_VARLINEAU, SHIVAN_DRAGON])
        .battlefield(P1, &[SERRA_ANGEL])
        .library(P0, &[ISLAND; 3])
        .card_in_hand(P0, instant("spit", true, hit))
        .build();
    let dragon = bf(&s, P0, &SHIVAN_DRAGON);
    let s = zero(&s, "spit", at(dragon));
    // Casting it put a counter on Estinien (its trigger resolved first).
    let s = resolve_stack(&s);
    assert_eq!(s.player(P1).life, 19);
    let s = attack(&to_declare_attackers(&s), P0, &[dragon], P1);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = block(&to_declare_blockers(&s), P1, angel, dragon);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let s = resolve_top(&s);
    assert!(s.player(P0).hand.is_empty());
}

/// Estinien himself still counts once he's gone (rule 608.2h).
#[test]
fn estinien_counts_himself_from_the_grave() {
    let s = Scenario::new()
        .battlefield(P0, &[ESTINIEN_VARLINEAU])
        .library(P0, &[ISLAND; 3])
        .card_in_hand(P0, kill())
        .build();
    let estinien = bf(&s, P0, &ESTINIEN_VARLINEAU);
    let s = attack(&to_declare_attackers(&s), P0, &[estinien], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_stack(&respond(&s, "kill", estinien));
    assert!(s.find_on_battlefield(P0, &ESTINIEN_VARLINEAU).is_none());
    assert_eq!((s.player(P0).life, s.player(P0).hand.len()), (19, 1));
}

// ----- G'raha Tia, Scion Reborn ------------------------------------------------

/// "You may pay X life, where X is that spell's mana value. If you do, create
/// a 1/1 colorless Hero creature token and put X +1/+1 counters on it. Do this
/// only once each turn."
#[test]
fn graha_tia_pays_life_for_a_hero_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[GRAHA_TIA_SCION_REBORN])
        .hand(P0, &[MIND_STONE, MIND_STONE, MIND_STONE, GRIZZLY_BEARS]);
    let s = plenty(s, P0).build();
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    assert!(s.stack.is_empty(), "a creature spell");
    // Declined: nothing, and not used up.
    let s = resolve_top(&cast(&s, P0, &MIND_STONE, vec![], Payment::from_pool()));
    let s = resolve_stack(&pay(&s, P0, None));
    assert!(named(&s, P0, "Hero").is_empty());
    let s = resolve_top(&cast(&s, P0, &MIND_STONE, vec![], Payment::from_pool()));
    let s = pay(&s, P0, Some(Payment::default()));
    assert_eq!(s.stack.len(), 1, "before the spell");
    assert_eq!(s.player(P0).life, 18);
    let hero = named(&s, P0, "Hero")[0];
    assert_eq!((pt(&s, hero), plus(&s, hero)), ((3, 3), 2));
    let s = resolve_stack(&s);
    let s = cast(&s, P0, &MIND_STONE, vec![], Payment::from_pool());
    let s = resolve_stack(&s);
    assert!(s.pending.is_none());
    assert_eq!(named(&s, P0, "Hero").len(), 1);
}

/// X on the stack counts in the mana value, and X may be 0: paying 0 life
/// still makes a 1/1 Hero.
#[test]
fn graha_tia_counts_x_and_zero() {
    let s = Scenario::new()
        .battlefield(P0, &[GRAHA_TIA_SCION_REBORN])
        .hand(P0, &[BLAZE])
        .card_in_hand(P0, instant("nothing", false, Effect::seq(vec![])));
    let s = plenty(s, P0).build();
    let blaze = GameAction::cast(P0, s.find_in_hand(P0, &BLAZE).unwrap())
        .targets(vec![Target::Player(P1)])
        .x(3)
        .payment(Payment::from_pool())
        .build();
    let x = pay(&resolve_top(&act(&s, blaze)), P0, Some(Payment::default()));
    assert_eq!(x.player(P0).life, 16);
    assert_eq!(plus(&x, named(&x, P0, "Hero")[0]), 4);
    let none = OracleId::new("nothing");
    let s = resolve_top(&cast(&s, P0, &none, vec![], Payment::from_pool()));
    let s = if s.pending.is_some() {
        pay(&s, P0, Some(Payment::default()))
    } else {
        s
    };
    assert_eq!(s.player(P0).life, 20);
    let hero = named(&s, P0, "Hero")[0];
    assert_eq!((pt(&s, hero), plus(&s, hero)), ((1, 1), 0));
}

/// The rulings on a countered spell, for G'raha Tia and Krile: the ability
/// resolves all the same, with the X the spell had (rule 608.2h).
#[test]
fn graha_tia_and_krile_remember_a_countered_spells_x() {
    for legend in [GRAHA_TIA_SCION_REBORN, KRILE_BALDESION] {
        let krile = legend == KRILE_BALDESION;
        let s = Scenario::new()
            .battlefield(P0, &[legend])
            .graveyard(P0, &[HILL_GIANT])
            .hand(P0, &[BLAZE])
            .card_in_hand(P0, counter_it());
        let s = plenty(s, P0).build();
        let blaze = GameAction::cast(P0, s.find_in_hand(P0, &BLAZE).unwrap())
            .targets(vec![Target::Player(P1)])
            .x(3)
            .payment(Payment::from_pool())
            .build();
        let mut s = act(&s, blaze);
        if krile {
            s = choose_targets(&s, P0, at(yard(&s, P0, &HILL_GIANT)));
        }
        let mut s = respond(&s, "counter", s.stack[0].source_object());
        // G'raha's trigger for the counterspell, declined; Krile has no
        // target for his.
        while s.find_in_graveyard(P0, &BLAZE).is_none() {
            s = if s.pending.is_some() {
                pay(&s, P0, None)
            } else {
                resolve_top(&s)
            };
        }
        let s = resolve_top(&s);
        if krile {
            assert!(option(&s, P0, 1).find_in_hand(P0, &HILL_GIANT).is_some());
        } else {
            let s = pay(&s, P0, Some(Payment::default()));
            assert_eq!(s.player(P0).life, 16);
            assert_eq!(plus(&s, named(&s, P0, "Hero")[0]), 4);
        }
    }
}

// ----- Kefka, Dancing Mad ------------------------------------------------------

/// Kefka's trigger resolved with `card` alone in the opponent's graveyard.
fn kefka_exiles(card: &OracleId) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[KEFKA_DANCING_MAD])
        .graveyard(P1, std::slice::from_ref(card))
        .graveyard(P0, &[GRIZZLY_BEARS])
        .build();
    let s = resolve_top(&to_end(&s));
    exiled(&s, card);
    yard(&s, P0, &GRIZZLY_BEARS);
    s
}

/// "Exile a card at random from each opponent's graveyard. You may cast any
/// number of spells from among cards exiled this way without paying their mana
/// costs. Then each player who owns a spell you cast this way loses life equal
/// to its mana value": lost as the ability resolves, before the spell does.
#[test]
fn kefka_casts_the_exiled_card_and_its_owner_loses_life() {
    let s = kefka_exiles(&LAVA_AXE);
    let axe = exiled(&s, &LAVA_AXE);
    let s = cast_from(&s, P0, axe, vec![Target::Player(P1)], free()).unwrap();
    assert_eq!(s.stack.len(), 1);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 15));
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 10);
    yard(&s, P1, &LAVA_AXE);

    // A permanent spell comes in under your control.
    let s = kefka_exiles(&SERRA_ANGEL);
    let angel = exiled(&s, &SERRA_ANGEL);
    let s = resolve_top(&cast_from(&s, P0, angel, vec![], free()).unwrap());
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P1).life, 15);
}

/// Declined, the card stays in exile and nobody loses life; a land can't be
/// cast; X is 0 (its rulings).
#[test]
fn kefka_declined_land_and_x() {
    let s = option(&kefka_exiles(&LAVA_AXE), P0, 0);
    assert!(s.stack.is_empty() && s.pending.is_none());
    exiled(&s, &LAVA_AXE);
    assert_eq!(s.player(P1).life, 20);

    let s = kefka_exiles(&FOREST);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P1).life, 20);

    let s = kefka_exiles(&BLAZE);
    let blaze = |x| {
        GameAction::cast(P0, exiled(&s, &BLAZE))
            .targets(vec![Target::Player(P1)])
            .x(x)
            .payment(free())
            .build()
    };
    assert!(apply(&s, blaze(2), &ApplyFlags::NONE).is_err());
    let s = act(&s, blaze(0));
    assert_eq!(s.player(P1).life, 19, "{{X}}{{R}} with X 0");
}

/// With several cards there, one is exiled; with none, nothing happens.
/// "During your turn, Kefka has indestructible."
#[test]
fn kefka_exiles_one_card_and_is_indestructible_on_your_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[KEFKA_DANCING_MAD])
        .graveyard(P1, &[FOREST, FOREST, FOREST])
        .unknown_library(P1, 3)
        .build();
    let kefka = bf(&s, P0, &KEFKA_DANCING_MAD);
    assert!(s.has_keyword(kefka, Keyword::Indestructible));
    let s = resolve_top(&to_end(&s));
    assert_eq!((s.exile.len(), s.player(P1).graveyard.len()), (1, 2));
    let s = advance_until(&s, |s| s.turn.number == 2 && s.priority.is_some());
    assert!(!s.has_keyword(kefka, Keyword::Indestructible));

    let s = Scenario::new()
        .battlefield(P0, &[KEFKA_DANCING_MAD])
        .build();
    let s = resolve_stack(&to_end(&s));
    assert!(s.pending.is_none());
    assert_eq!(s.player(P1).life, 20);
}

/// "Loses life equal to its mana value": the spell's, so an Adventure's own.
#[test]
fn kefka_counts_the_spell_not_the_card() {
    let s = kefka_exiles(&BONECRUSHER_GIANT_STOMP);
    let card = exiled(&s, &BONECRUSHER_GIANT_STOMP);
    let stomp = cast_adventure(&s, P0, card, vec![Target::Player(P1)], free()).unwrap();
    assert_eq!(stomp.player(P1).life, 18);
    let giant = cast_from(&s, P0, card, vec![], free()).unwrap();
    assert_eq!(giant.player(P1).life, 17);
}

// ----- Kimahri, Valiant Guardian -----------------------------------------------

/// "Put a +1/+1 counter on Kimahri and tap target creature an opponent
/// controls. Then you may have Kimahri become a copy of that creature, except
/// its name is Kimahri, Valiant Guardian and it has vigilance and this
/// ability."
#[test]
fn kimahri_becomes_a_copy_and_keeps_the_ability() {
    let s = Scenario::new()
        .battlefield(P0, &[KIMAHRI_VALIANT_GUARDIAN])
        .battlefield(P1, &[WIND_DRAKE, HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let kimahri = bf(&s, P0, &KIMAHRI_VALIANT_GUARDIAN);
    let (drake, giant) = (bf(&s, P1, &WIND_DRAKE), bf(&s, P1, &HILL_GIANT));
    let s = resolve_top(&choose_targets(&to_combat(&s), P0, at(drake)));
    // Before the choice: the counter and the tapping are done.
    assert_eq!(plus(&s, kimahri), 1);
    assert!(s.object(drake).unwrap().tapped);
    let declined = option(&s, P0, 0);
    assert_eq!(pt(&declined, kimahri), (4, 4));
    let s = option(&s, P0, 1);
    let now = s.characteristics(kimahri).unwrap();
    assert_eq!(now.name, "Kimahri, Valiant Guardian");
    assert!(now.has_subtype("Drake") && !now.has_subtype("Cat"));
    assert!(!now.supertypes.contains(&Supertype::Legendary));
    assert_eq!(pt(&s, kimahri), (3, 3), "2/2 and a counter");
    assert!(s.has_keyword(kimahri, Keyword::Flying) && s.has_keyword(kimahri, Keyword::Vigilance));
    // Its next turn: the ability again, and what it copies is replaced.
    let s = advance_until(&s, |s| s.turn.number == 3);
    let s = resolve_top(&choose_targets(&to_combat(&s), P0, at(giant)));
    let s = option(&s, P0, 1);
    assert_eq!(pt(&s, kimahri), (5, 5), "3/3 and two counters");
    assert!(!s.has_keyword(kimahri, Keyword::Flying));
    assert_eq!(named(&s, P0, "Kimahri, Valiant Guardian"), [kimahri]);
}

/// Its ruling: with the target gone, no counter either.
#[test]
fn kimahri_does_nothing_without_its_target() {
    let s = Scenario::new()
        .battlefield(P0, &[KIMAHRI_VALIANT_GUARDIAN])
        .battlefield(P1, &[WIND_DRAKE])
        .card_in_hand(
            P0,
            instant("kill", true, Effect::Destroy(Objects::Target(0))),
        )
        .build();
    let drake = bf(&s, P1, &WIND_DRAKE);
    let s = choose_targets(&to_combat(&s), P0, at(drake));
    let s = resolve_top(&zero(&s, "kill", at(drake)));
    assert!(s.pending.is_none());
    assert_eq!(plus(&s, bf(&s, P0, &KIMAHRI_VALIANT_GUARDIAN)), 0);
}

/// Kimahri gone, the target is tapped and nothing else happens: the card in
/// the graveyard gets no counter and copies nothing (rule 400.7).
#[test]
fn kimahri_gone_only_taps() {
    let s = Scenario::new()
        .battlefield(P0, &[KIMAHRI_VALIANT_GUARDIAN])
        .battlefield(P1, &[WIND_DRAKE])
        .card_in_hand(P0, kill())
        .build();
    let (kimahri, drake) = (
        bf(&s, P0, &KIMAHRI_VALIANT_GUARDIAN),
        bf(&s, P1, &WIND_DRAKE),
    );
    let s = choose_targets(&to_combat(&s), P0, at(drake));
    let s = resolve_top(&zero(&s, "kill", at(kimahri)));
    let s = if s.pending.is_some() {
        option(&s, P0, 1)
    } else {
        s
    };
    assert!(s.object(drake).unwrap().tapped);
    let card = yard(&s, P0, &KIMAHRI_VALIANT_GUARDIAN);
    assert!(s.object(card).unwrap().counters.is_empty());
    assert!(s.characteristics(card).unwrap().has_subtype("Cat"));
}

// ----- Krile Baldesion ---------------------------------------------------------

/// "You may return target creature card with mana value equal to that spell's
/// mana value from your graveyard to your hand. Do this only once each turn."
#[test]
fn krile_returns_a_creature_of_the_same_mana_value() {
    let s = Scenario::new()
        .battlefield(P0, &[KRILE_BALDESION])
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT, SAVANNAH_LIONS])
        .hand(P0, &[MIND_STONE, MIND_STONE, SOL_RING, BLAZE]);
    let s = plenty(s, P0).build();
    let s = cast(&s, P0, &MIND_STONE, vec![], Payment::from_pool());
    let [bears, giant, lions] =
        [GRIZZLY_BEARS, HILL_GIANT, SAVANNAH_LIONS].map(|c| yard(&s, P0, &c));
    for wrong in [giant, lions] {
        let action = GameAction::ChooseTargets {
            player: P0,
            targets: at(wrong),
        };
        assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
    }
    // Declined, so not used up.
    let s = resolve_top(&choose_targets(&s, P0, at(bears)));
    let s = resolve_stack(&option(&s, P0, 0));
    yard(&s, P0, &GRIZZLY_BEARS);
    // Blaze with X = 3 has mana value 4, the Giant's.
    let blaze = GameAction::cast(P0, s.find_in_hand(P0, &BLAZE).unwrap())
        .targets(vec![Target::Player(P1)])
        .x(3)
        .payment(Payment::from_pool())
        .build();
    let s = resolve_top(&choose_targets(&act(&s, blaze), P0, at(giant)));
    let s = resolve_stack(&option(&s, P0, 1));
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
    // Done this turn.
    let s = cast(&s, P0, &SOL_RING, vec![], Payment::from_pool());
    assert!(s.pending.is_none() && s.stack.len() == 1);
}

// ----- Locke, Treasure Hunter --------------------------------------------------

/// "Locke can't be blocked by creatures with greater power."
#[test]
fn locke_slips_past_stronger_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[LOCKE_TREASURE_HUNTER])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let locke = bf(&s, P0, &LOCKE_TREASURE_HUNTER);
    let s = attack(&to_declare_attackers(&s), P0, &[locke], P1);
    let s = to_declare_blockers(&s);
    let (giant, bears) = (bf(&s, P1, &HILL_GIANT), bf(&s, P1, &GRIZZLY_BEARS));
    assert!(try_declare_blocks(&s, P1, &[(giant, locke)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(bears, locke)]).is_ok());
}

/// Locke has attacked and each player milled the top card given.
fn locke_mugs(mine: OracleId, theirs: OracleId) -> GameState {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                LOCKE_TREASURE_HUNTER,
                VEDALKEN_ORRERY,
                FOREST,
                FOREST,
                MOUNTAIN,
                MOUNTAIN,
            ],
        )
        .library(P0, &[mine, ISLAND])
        .library(P1, &[theirs, ISLAND])
        .build();
    let locke = bf(&s, P0, &LOCKE_TREASURE_HUNTER);
    let s = resolve_top(&attack(&to_declare_attackers(&s), P0, &[locke], P1));
    assert_eq!(
        (s.player(P0).graveyard.len(), s.player(P1).graveyard.len()),
        (1, 1)
    );
    s
}

/// "If a land card was milled this way, create a Treasure token": one, however
/// many lands were milled.
#[test]
fn locke_finds_one_treasure_for_lands() {
    for (mine, theirs, treasures) in [
        (FOREST, FOREST, 1),
        (SHOCK, FOREST, 1),
        (FOREST, SHOCK, 1),
        (SHOCK, SHOCK, 0),
    ] {
        let s = locke_mugs(mine, theirs);
        assert_eq!(named(&s, P0, "Treasure").len(), treasures);
    }
}

/// "Until end of turn, you may cast a spell from among those cards": one of
/// them, whoever's, paying for it.
#[test]
fn locke_casts_one_of_the_milled_cards() {
    let s = locke_mugs(GRIZZLY_BEARS, SHOCK);
    let forests: Vec<ObjectId> = named(&s, P0, "Forest");
    let mountain = named(&s, P0, "Mountain")[0];
    let bears = |s: &GameState| {
        cast_from(
            s,
            P0,
            yard(s, P0, &GRIZZLY_BEARS),
            vec![],
            Payment::tap(&forests),
        )
    };
    let shock = |s: &GameState, payment| {
        cast_from(
            s,
            P0,
            yard(s, P1, &SHOCK),
            vec![Target::Player(P1)],
            payment,
        )
    };
    assert!(shock(&s, Payment::default()).is_err(), "it isn't free");
    let mine = resolve_top(&bears(&s).unwrap());
    assert!(mine.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(shock(&mine, Payment::tap(&[mountain])).is_err(), "only one");
    let theirs = resolve_top(&shock(&s, Payment::tap(&[mountain])).unwrap());
    assert_eq!(theirs.player(P1).life, 18);
    yard(&theirs, P1, &SHOCK);
    assert!(bears(&theirs).is_err(), "only one");
    let end = to_end(&s);
    assert!(shock(&end, Payment::tap(&[mountain])).is_ok(), "all turn");
    let next = advance_until(&s, |s| s.turn.number == 2 && s.priority == Some(P0));
    assert!(shock(&next, Payment::tap(&[mountain])).is_err());
}

/// A milled land can't be played, on this turn or with this permission.
#[test]
fn locke_does_not_play_lands() {
    let s = locke_mugs(FOREST, SHOCK);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let forest = yard(&s, P0, &FOREST);
    let play = GameAction::play_land(P0, forest).build();
    assert!(apply(&s, play, &ApplyFlags::NONE).is_err());
}

/// A card is milled whichever zone it goes to instead (rule 701.17c): it can
/// be cast from exile, and a land counts.
#[test]
fn locke_finds_the_milled_cards_in_exile() {
    for (theirs, treasures) in [(SHOCK, 0), (FOREST, 1)] {
        let s = Scenario::new()
            .battlefield(P0, &[LOCKE_TREASURE_HUNTER, LEYLINE_OF_THE_VOID, MOUNTAIN])
            .library(P0, &[SOL_RING, ISLAND])
            .library(P1, &[theirs.clone(), ISLAND])
            .build();
        let locke = bf(&s, P0, &LOCKE_TREASURE_HUNTER);
        let s = resolve_top(&attack(&to_declare_attackers(&s), P0, &[locke], P1));
        assert_eq!(named(&s, P0, "Treasure").len(), treasures);
        let card = exiled(&s, &theirs);
        let pay = Payment::tap(&[bf(&s, P0, &MOUNTAIN)]);
        let shock = cast_from(&s, P0, card, vec![Target::Player(P1)], pay);
        assert_eq!(shock.is_ok(), treasures == 0);
    }
}

// ----- Lyse Hext ---------------------------------------------------------------

/// "Noncreature spells you cast cost {1} less to cast."
#[test]
fn lyse_makes_noncreature_spells_cheaper() {
    let s = Scenario::new()
        .battlefield(P0, &[LYSE_HEXT])
        .battlefield(P0, &[FOREST; 4])
        .hand(P0, &[MIND_STONE, GRIZZLY_BEARS])
        .build();
    let held = |c: &OracleId| s.find_in_hand(P0, c).unwrap();
    assert_eq!(lands_needed(&s, held(&MIND_STONE), vec![], false), 1);
    assert_eq!(lands_needed(&s, held(&GRIZZLY_BEARS), vec![], false), 2);
}

/// "As long as you've cast two or more noncreature spells this turn, Lyse Hext
/// has double strike": counted before she entered too, creature spells not.
#[test]
fn lyse_strikes_twice_after_two_noncreature_spells() {
    let s = Scenario::new()
        .hand(P0, &[LYSE_HEXT, SOL_RING, MIND_STONE])
        .unknown_library(P1, 3);
    let s = plenty(s, P0).build();
    let s = play(&s, P0, &SOL_RING, vec![]);
    let s = play(&s, P0, &LYSE_HEXT, vec![]);
    let lyse = bf(&s, P0, &LYSE_HEXT);
    assert!(
        !s.has_keyword(lyse, Keyword::DoubleStrike),
        "one noncreature spell"
    );
    let s = resolve_stack(&cast(&s, P0, &MIND_STONE, vec![], Payment::from_pool()));
    assert!(s.has_keyword(lyse, Keyword::DoubleStrike));
    assert_eq!(pt(&s, lyse), (3, 3), "prowess");
    let s = advance_until(&s, |s| s.turn.number == 2 && s.priority.is_some());
    assert!(!s.has_keyword(lyse, Keyword::DoubleStrike));
}

// ----- Mog, Moogle Warrior -----------------------------------------------------

/// "Each player may discard a card. Each player who discarded a card this way
/// draws a card. If a creature card was discarded this way, you create a 1/2
/// white Moogle creature token with lifelink. Then if a noncreature card was
/// discarded this way, put a +1/+1 counter on each Moogle you control."
#[test]
fn mog_dances() {
    // (your discard, theirs, tokens, counters on each Moogle)
    let cases: [(Option<OracleId>, Option<OracleId>, usize, u32); 6] = [
        (None, None, 0, 0),
        (Some(GRIZZLY_BEARS), None, 1, 0),
        (None, Some(GRIZZLY_BEARS), 1, 0),
        (Some(SHOCK), Some(SHOCK), 0, 1),
        (Some(GRIZZLY_BEARS), Some(SHOCK), 1, 1),
        (Some(GRIZZLY_BEARS), Some(GRIZZLY_BEARS), 1, 0),
    ];
    for (mine, theirs, tokens, counters) in cases {
        let s = Scenario::new()
            .battlefield(P0, &[MOG_MOOGLE_WARRIOR, BEAR_CUB])
            .hand(P0, &[GRIZZLY_BEARS, SHOCK])
            .hand(P1, &[GRIZZLY_BEARS, SHOCK])
            .library(P0, &[ISLAND; 3])
            .library(P1, &[ISLAND; 3])
            .build();
        let mut s = resolve_top(&to_end(&s));
        for (player, card) in [(P0, &mine), (P1, &theirs)] {
            assert_eq!(s.player(P0).graveyard.len(), 0, "discarded together");
            let pick = card
                .iter()
                .map(|c| s.find_in_hand(player, c).unwrap())
                .collect();
            s = choose(&s, player, pick);
        }
        assert!(s.pending.is_none() && s.stack.is_empty());
        for (player, card) in [(P0, &mine), (P1, &theirs)] {
            let discarded = card.iter().count();
            assert_eq!(s.player(player).graveyard.len(), discarded);
            assert_eq!(s.find_in_hand(player, &ISLAND).is_some(), discarded == 1);
        }
        let made = named(&s, P0, "Moogle");
        assert_eq!(made.len(), tokens);
        for id in made.iter().chain([&bf(&s, P0, &MOG_MOOGLE_WARRIOR)]) {
            assert_eq!(plus(&s, *id), counters);
            assert!(s.has_keyword(*id, Keyword::Lifelink));
        }
        assert_eq!(plus(&s, bf(&s, P0, &BEAR_CUB)), 0);
    }
}

// ----- Noctis, Heir Apparent ---------------------------------------------------

/// A `{0}` instant creating a 1/1 token.
fn recruit() -> CardDefinition {
    let token = CardDefinition::creature_token("Recruit", &[], &["Soldier"], 1, 1);
    instant("recruit", false, Effect::create_tokens(token, 1))
}

/// "Whenever a creature you control enters during combat, you may attach
/// target Equipment you control to target creature you control."
#[test]
fn noctis_arms_a_creature_when_one_enters_during_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[NOCTIS_HEIR_APPARENT, BONESPLITTER])
        .card_in_hand(P0, recruit())
        .build();
    let main = zero(&s, "recruit", vec![]);
    assert!(
        main.pending.is_none() && main.stack.is_empty(),
        "not during combat"
    );
    let noctis = bf(&s, P0, &NOCTIS_HEIR_APPARENT);
    let s = attack(&to_declare_attackers(&s), P0, &[noctis], P1);
    let s = zero(&s, "recruit", vec![]);
    let equipment = bf(&s, P0, &BONESPLITTER);
    let s = choose_targets(
        &s,
        P0,
        vec![Target::Object(equipment), Target::Object(noctis)],
    );
    let s = resolve_top(&s);
    assert_eq!(pt(&option(&s, P0, 0), noctis), (2, 3));
    assert_eq!(pt(&option(&s, P0, 1), noctis), (4, 3));
}

fn warp_strike(s: &GameState) -> GameState {
    let s = use_ability(s, P0, &NOCTIS_HEIR_APPARENT, "Warp-Strike", vec![]).unwrap();
    let s = resolve_top(&s);
    exiled(&s, &NOCTIS_HEIR_APPARENT);
    s
}

/// "{3}: Exile Noctis. Return it to the battlefield under its owner's control
/// tapped and attacking at the beginning of that player's next declare
/// attackers step. It can't be blocked that combat": this turn's, if it's
/// still to come, even with no attackers declared.
#[test]
fn noctis_returns_attacking_and_unblockable() {
    let s = Scenario::new()
        .battlefield(P0, &[NOCTIS_HEIR_APPARENT, BONESPLITTER])
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = warp_strike(&s);
    let s = attack(&to_declare_attackers(&s), P0, &[], P1);
    assert_eq!((s.turn.number, s.turn.step), (1, Step::DeclareAttackers));
    let s = resolve_top(&s);
    let noctis = bf(&s, P0, &NOCTIS_HEIR_APPARENT);
    let o = s.object(noctis).unwrap();
    assert!(o.tapped && o.is_attacking());
    // It entered during combat: its own first ability.
    let equipment = bf(&s, P0, &BONESPLITTER);
    let s = choose_targets(
        &s,
        P0,
        vec![Target::Object(equipment), Target::Object(noctis)],
    );
    let s = option(&resolve_top(&s), P0, 1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage
            || matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    if s.pending.is_some() {
        let cub = bf(&s, P1, &BEAR_CUB);
        assert!(try_declare_blocks(&s, P1, &[(cub, noctis)]).is_err());
    }
    let s = to_damage(&s);
    assert_eq!(s.player(P1).life, 16);
    // "That combat" only.
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = to_declare_blockers(&attack(&s, P0, &[noctis], P1));
    let cub = bf(&s, P1, &BEAR_CUB);
    assert!(try_declare_blocks(&s, P1, &[(cub, noctis)]).is_ok());
}

/// Used once this turn's declare attackers step has begun, it returns in the
/// next one, on that player's next turn.
#[test]
fn noctis_returns_next_turn_once_attackers_are_declared() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[NOCTIS_HEIR_APPARENT])
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let noctis = bf(&s, P0, &NOCTIS_HEIR_APPARENT);
    let s = warp_strike(&attack(&s, P0, &[noctis], P1));
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::End);
    exiled(&s, &NOCTIS_HEIR_APPARENT);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::DeclareAttackers && !s.stack.is_empty()
    });
    assert_eq!(s.turn.number, 3);
    let s = resolve_top(&s);
    assert!(
        s.object(bf(&s, P0, &NOCTIS_HEIR_APPARENT))
            .unwrap()
            .is_attacking()
    );
}

/// "Under its owner's control ... that player's next declare attackers step":
/// a Noctis you control but the opponent owns comes back on their turn.
#[test]
fn noctis_returns_to_its_owner() {
    let s = Scenario::new()
        .battlefield(P1, &[NOCTIS_HEIR_APPARENT])
        .hand(P0, &[ACT_OF_TREASON])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5);
    let s = plenty(s, P0).build();
    let s = play(
        &s,
        P0,
        &ACT_OF_TREASON,
        at(bf(&s, P1, &NOCTIS_HEIR_APPARENT)),
    );
    let s = warp_strike(&s);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::DeclareAttackers && !s.stack.is_empty()
    });
    assert_eq!((s.turn.number, s.turn.active_player), (2, P1));
    let s = resolve_top(&s);
    assert!(
        s.object(bf(&s, P1, &NOCTIS_HEIR_APPARENT))
            .unwrap()
            .is_attacking()
    );
    let s = to_damage(&s);
    assert_eq!(s.player(P0).life, 18);
}

/// Killed in response, it isn't exiled and doesn't return (400.7).
#[test]
fn noctis_killed_in_response_stays_dead() {
    let s = Scenario::new()
        .battlefield(P0, &[NOCTIS_HEIR_APPARENT])
        .card_in_hand(
            P0,
            instant("kill", true, Effect::Destroy(Objects::Target(0))),
        )
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let noctis = bf(&s, P0, &NOCTIS_HEIR_APPARENT);
    let s = use_ability(&s, P0, &NOCTIS_HEIR_APPARENT, "Warp-Strike", vec![]).unwrap();
    let s = resolve_stack(&zero(&s, "kill", at(noctis)));
    let s = attack(&to_declare_attackers(&s), P0, &[], P1);
    let s = resolve_stack(&s);
    yard(&s, P0, &NOCTIS_HEIR_APPARENT);
}

// ----- Papalymo Totolymo -------------------------------------------------------

/// "Whenever you cast a noncreature spell, Papalymo Totolymo deals 1 damage to
/// each opponent and you gain 1 life." "Each opponent who lost life this turn
/// sacrifices a creature with the greatest power among creatures they control."
#[test]
fn papalymo_drains_then_sacrifices_the_strongest() {
    let base = Scenario::new()
        .battlefield(P0, &[PAPALYMO_TOTOLYMO])
        .battlefield(P1, &[GRIZZLY_BEARS, SHIVAN_DRAGON, HILL_GIANT])
        .hand(P0, &[SOL_RING]);
    let base = plenty(base, P0).build();
    let sacrifice = |s: &GameState| {
        resolve_top(&use_ability(s, P0, &PAPALYMO_TOTOLYMO, "Sacrifice", vec![]).unwrap())
    };
    // No life lost yet this turn: nothing.
    let s = sacrifice(&base);
    yard(&s, P0, &PAPALYMO_TOTOLYMO);
    assert_eq!(s.player(P1).graveyard.len(), 0);

    let s = cast(&base, P0, &SOL_RING, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (21, 19));
    let s = sacrifice(&resolve_stack(&s));
    assert_eq!(s.player(P1).graveyard.len(), 1);
    yard(&s, P1, &SHIVAN_DRAGON);
}

/// Tied for the greatest power, the opponent chooses among those.
#[test]
fn papalymo_lets_them_choose_among_the_tied() {
    let s = Scenario::new()
        .battlefield(P0, &[PAPALYMO_TOTOLYMO])
        .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB, SAVANNAH_LIONS, MEMNITE])
        .hand(P0, &[SOL_RING]);
    let s = plenty(s, P0).build();
    let s = resolve_stack(&cast(&s, P0, &SOL_RING, vec![], Payment::from_pool()));
    let s = use_ability(&s, P0, &PAPALYMO_TOTOLYMO, "Sacrifice", vec![]).unwrap();
    let s = resolve_top(&s);
    let (cub, memnite) = (bf(&s, P1, &BEAR_CUB), bf(&s, P1, &MEMNITE));
    let wrong = GameAction::ChooseObjects {
        player: P1,
        objects: vec![memnite],
    };
    assert!(apply(&s, wrong, &ApplyFlags::NONE).is_err());
    let s = choose(&s, P1, vec![cub]);
    yard(&s, P1, &BEAR_CUB);
}

// ----- Red XIII, Proud Warrior -------------------------------------------------

/// "Other modified creatures you control have vigilance and trample": with a
/// counter of any kind, any player's Equipment or your Aura, but not another
/// player's Aura, and only your creatures.
#[test]
fn red_xiii_shares_with_modified_creatures() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                RED_XIII_PROUD_WARRIOR,
                GRIZZLY_BEARS,
                BEAR_CUB,
                HILL_GIANT,
                MEMNITE,
                SERRA_ANGEL,
            ],
        )
        .counters(P0, &GRIZZLY_BEARS, CounterKind::Named("charge".into()), 1)
        .attached(P1, &BONESPLITTER, P0, &BEAR_CUB)
        .attached(P0, &HOLY_STRENGTH, P0, &HILL_GIANT)
        .attached(P1, &HOLY_STRENGTH, P0, &MEMNITE)
        .battlefield(P1, &[ORNITHOPTER])
        .counters(P1, &ORNITHOPTER, CounterKind::PlusOnePlusOne, 1)
        .build();
    let shares = |player, card: &OracleId| {
        let id = bf(&s, player, card);
        let both = [Keyword::Vigilance, Keyword::Trample].map(|k| s.has_keyword(id, k));
        both == [true, true]
    };
    for card in [RED_XIII_PROUD_WARRIOR, GRIZZLY_BEARS, BEAR_CUB, HILL_GIANT] {
        assert!(shares(P0, &card), "{card}");
    }
    assert!(!shares(P0, &MEMNITE), "the opponent's Aura");
    assert!(!s.has_keyword(bf(&s, P0, &SERRA_ANGEL), Keyword::Trample));
    assert!(!shares(P1, &ORNITHOPTER));
}

/// "When Red XIII enters, return target Aura or Equipment card from your
/// graveyard to your hand."
#[test]
fn red_xiii_remembers_an_aura_or_equipment() {
    let s = Scenario::new()
        .hand(P0, &[RED_XIII_PROUD_WARRIOR])
        .graveyard(P0, &[BONESPLITTER, HOLY_STRENGTH, MIND_STONE])
        .graveyard(P1, &[BONESPLITTER]);
    let s = play(&plenty(s, P0).build(), P0, &RED_XIII_PROUD_WARRIOR, vec![]);
    for wrong in [yard(&s, P0, &MIND_STONE), yard(&s, P1, &BONESPLITTER)] {
        let action = GameAction::ChooseTargets {
            player: P0,
            targets: at(wrong),
        };
        assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
    }
    for card in [BONESPLITTER, HOLY_STRENGTH] {
        let s = resolve_top(&choose_targets(&s, P0, at(yard(&s, P0, &card))));
        assert!(s.find_in_hand(P0, &card).is_some());
    }
}

// ----- Sephiroth, Fallen Hero --------------------------------------------------

/// "You may put a cell counter on target creature. Until end of turn, each
/// modified creature you control has base power and toughness 7/5": counters
/// still add to it, and declining the counter doesn't stop the rest.
#[test]
fn sephiroth_makes_modified_creatures_seven_five() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[SEPHIROTH_FALLEN_HERO, GRIZZLY_BEARS, BEAR_CUB, HILL_GIANT],
        )
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .battlefield(P1, &[MEMNITE])
        .counters(P1, &MEMNITE, CounterKind::PlusOnePlusOne, 1)
        .card_in_hand(
            P0,
            instant(
                "charge",
                true,
                Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: charge(),
                    count: 1.into(),
                },
            ),
        )
        .unknown_library(P1, 3)
        .build();
    let [sephiroth, bears, cub, giant] =
        [SEPHIROTH_FALLEN_HERO, GRIZZLY_BEARS, BEAR_CUB, HILL_GIANT].map(|c| bf(&s, P0, &c));
    let s = attack(&to_declare_attackers(&s), P0, &[sephiroth], P1);
    let s = resolve_top(&choose_targets(&s, P0, at(bears)));
    let yes = option(&s, P0, 1);
    let cell = CounterKind::Named("cell".into());
    assert_eq!(yes.object(bears).unwrap().counter(&cell), 1);
    assert_eq!(
        [bears, cub, giant].map(|c| pt(&yes, c)),
        [(7, 5), (8, 6), (3, 3)]
    );
    assert_eq!(pt(&yes, bf(&yes, P1, &MEMNITE)), (2, 2));
    // Only those modified as it resolved (611.2c).
    let later = zero(&yes, "charge", at(giant));
    assert_eq!(pt(&later, giant), (3, 3));
    let next = advance_until(&yes, |s| s.turn.number == 2 && s.priority.is_some());
    assert_eq!([bears, cub].map(|c| pt(&next, c)), [(2, 2), (3, 3)]);

    let no = option(&s, P0, 0);
    assert_eq!([bears, cub].map(|c| pt(&no, c)), [(2, 2), (8, 6)]);
}

/// "{3}, Sacrifice a modified creature: Return this card from your graveyard
/// to the battlefield tapped."
#[test]
fn sephiroth_returns_for_a_modified_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .counters(P0, &BEAR_CUB, charge(), 1)
        .graveyard(P0, &[SEPHIROTH_FALLEN_HERO])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let (bears, cub) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &BEAR_CUB));
    let card = yard(&s, P0, &SEPHIROTH_FALLEN_HERO);
    let i = ability_index(&s, card, "The Reunion");
    let reunion = |c| activate(&s, P0, card, i, vec![], sacrificing(c));
    assert!(reunion(bears).is_err());
    let s = resolve_top(&reunion(cub).unwrap());
    yard(&s, P0, &BEAR_CUB);
    let back = bf(&s, P0, &SEPHIROTH_FALLEN_HERO);
    assert!(s.object(back).unwrap().tapped);
}

// ----- Seifer, Balamb Rival ------------------------------------------------------

/// First strike; "Whenever you attack a player, goad target creature that
/// player controls."
#[test]
fn seifer_goads_a_creature_of_the_player_attacked() {
    let s = Scenario::new()
        .battlefield(P0, &[SEIFER_BALAMB_RIVAL, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let seifer = bf(&s, P0, &SEIFER_BALAMB_RIVAL);
    assert!(s.has_keyword(seifer, Keyword::FirstStrike));
    let [bears, giant] = [bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT)];
    let s = attack(&to_declare_attackers(&s), P0, &[seifer, bears], P1);
    let own = GameAction::ChooseTargets {
        player: P0,
        targets: at(bears),
    };
    assert!(apply(&s, own, &ApplyFlags::NONE).is_err(), "not theirs");
    let s = choose_targets(&s, P0, at(giant));
    assert_eq!(s.stack.len(), 1, "once for the player");
    let s = resolve_top(&s);
    assert_eq!(s.goaders(giant), vec![P0]);
}

/// "Whenever a creature attacking one of your opponents becomes blocked by
/// two or more creatures, that attacking creature gains deathtouch until end
/// of turn": not one with a single blocker, nor one attacking their
/// planeswalker, nor one attacking you.
#[test]
fn seifer_gives_deathtouch_to_a_creature_two_block() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[SEIFER_BALAMB_RIVAL, GRIZZLY_BEARS, BEAR_CUB, HILL_GIANT],
        )
        .battlefield(P1, &[CHANDRA_NALAAR])
        .battlefield(P1, &[SERRA_ANGEL; 5])
        .build();
    let [bears, cub, giant] = [&GRIZZLY_BEARS, &BEAR_CUB, &HILL_GIANT].map(|c| bf(&s, P0, c));
    let angels = s.find_all_on_battlefield(P1, &SERRA_ANGEL);
    let chandra = AttackTarget::Planeswalker(bf(&s, P1, &CHANDRA_NALAAR));
    let you = AttackTarget::Player(P1);
    let attackers = [(bears, you), (cub, you), (giant, chandra)]
        .map(|(attacker, target)| AttackDeclaration { attacker, target })
        .to_vec();
    let s = act(
        &to_declare_attackers(&s),
        GameAction::declare_attackers(P0, attackers).build(),
    );
    let s = to_declare_blockers(&resolve_top(&choose_targets(&s, P0, at(angels[0]))));
    let pairs = [
        (angels[0], bears),
        (angels[1], bears),
        (angels[2], cub),
        (angels[3], giant),
        (angels[4], giant),
    ];
    let s = try_declare_blocks(&s, P1, &pairs).unwrap();
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.has_keyword(bears, Keyword::Deathtouch));
    assert!(!s.has_keyword(cub, Keyword::Deathtouch), "one blocker");
    assert!(!s.has_keyword(giant, Keyword::Deathtouch), "a planeswalker");

    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SEIFER_BALAMB_RIVAL, GRIZZLY_BEARS])
        .battlefield(P1, &[COLOSSAL_DREADMAW])
        .build();
    let beast = bf(&s, P1, &COLOSSAL_DREADMAW);
    let s = to_declare_blockers(&attack(&s, P1, &[beast], P0));
    let pairs = [&SEIFER_BALAMB_RIVAL, &GRIZZLY_BEARS].map(|c| (bf(&s, P0, c), beast));
    let s = try_declare_blocks(&s, P0, &pairs).unwrap();
    assert!(s.stack.is_empty(), "attacking you");
}

// ----- Setzer, Wandering Gambler -----------------------------------------------

/// "When Setzer enters, create The Blackjack, a legendary 3/3 colorless
/// Vehicle artifact token with flying and crew 2."
#[test]
fn setzer_brings_the_blackjack() {
    let s = plenty(Scenario::new().hand(P0, &[SETZER_WANDERING_GAMBLER]), P0).build();
    let s = resolve_stack(&play(&s, P0, &SETZER_WANDERING_GAMBLER, vec![]));
    let ship = named(&s, P0, "The Blackjack")[0];
    let c = s.characteristics(ship).unwrap();
    assert!(c.supertypes.contains(&Supertype::Legendary));
    assert!(!c.types.contains(&CardType::Creature));
    let setzer = bf(&s, P0, &SETZER_WANDERING_GAMBLER);
    let i = ability_index(&s, ship, "Crew");
    let s = resolve_top(&activate(&s, P0, ship, i, vec![], tapping(&[setzer])).unwrap());
    assert_eq!(pt(&s, ship), (3, 3));
    assert!(s.has_keyword(ship, Keyword::Flying));
}

/// "Whenever a Vehicle you control deals combat damage to a player, flip a
/// coin. Whenever you win a coin flip, create two tapped Treasure tokens."
#[test]
fn setzer_flips_for_treasure() {
    let vehicle = || {
        CardDefinition::artifact(OracleId::new("wagon"), "Wagon", "{3}")
            .with_subtypes(&["Vehicle"])
            .with_pt(2, 2)
            .with_ability(Ability::crew(2))
    };
    let mut won = 0;
    for seed in 0..12 {
        let s = Scenario::new()
            .seed(seed)
            .battlefield(P0, &[SETZER_WANDERING_GAMBLER, GRIZZLY_BEARS])
            .permanent(P0, vehicle())
            .build();
        let (setzer, wagon) = (
            bf(&s, P0, &SETZER_WANDERING_GAMBLER),
            named(&s, P0, "Wagon")[0],
        );
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let i = ability_index(&s, wagon, "Crew");
        let s = activate(&s, P0, wagon, i, vec![], tapping(&[setzer])).unwrap();
        let s = to_declare_attackers(&resolve_top(&s));
        let s = attack(&s, P0, &[bears, wagon], P1);
        let s = to_damage(&s);
        assert_eq!(s.stack.len(), 1, "for the Vehicle alone");
        let s = resolve_top(&s);
        if s.stack.is_empty() {
            assert!(named(&s, P0, "Treasure").is_empty());
        } else {
            won += 1;
            let s = resolve_top(&s);
            let treasures = named(&s, P0, "Treasure");
            assert_eq!(treasures.len(), 2);
            assert!(treasures.iter().all(|t| s.object(*t).unwrap().tapped));
        }
    }
    assert!(won > 0 && won < 12);
}

// ----- Shelinda, Yevon Acolyte -------------------------------------------------

/// "Put a +1/+1 counter on that creature if its power is less than Shelinda's
/// power. Otherwise, put a +1/+1 counter on Shelinda": equal powers aren't
/// less.
#[test]
fn shelinda_blesses_the_weaker() {
    let s = Scenario::new()
        .battlefield(P0, &[SHELINDA_YEVON_ACOLYTE])
        .hand(P0, &[MEMNITE, GRIZZLY_BEARS, HILL_GIANT, BEAR_CUB]);
    let s = plenty(s, P0).build();
    let shelinda = bf(&s, P0, &SHELINDA_YEVON_ACOLYTE);
    let mut s = s;
    // Memnite 1 < 2; Bears 2 = 2; Cub 2 < 3; Giant 3 = 3.
    for (card, on_it, on_her) in [
        (MEMNITE, 1, 0),
        (GRIZZLY_BEARS, 0, 1),
        (BEAR_CUB, 1, 1),
        (HILL_GIANT, 0, 2),
    ] {
        s = resolve_stack(&play(&s, P0, &card, vec![]));
        assert_eq!(plus(&s, bf(&s, P0, &card)), on_it, "{card}");
        assert_eq!(plus(&s, shelinda), on_her, "{card}");
    }
}

/// The powers are compared as it resolves (608.2h), and a creature that has
/// left is compared as it last was.
#[test]
fn shelinda_compares_as_it_resolves() {
    let s = Scenario::new()
        .battlefield(P0, &[SHELINDA_YEVON_ACOLYTE])
        .hand(P0, &[HILL_GIANT, MEMNITE])
        .card_in_hand(
            P0,
            instant(
                "shrink",
                true,
                Effect::Pump {
                    what: Objects::Target(0),
                    power: (-2).into(),
                    toughness: 0.into(),
                },
            ),
        )
        .card_in_hand(
            P0,
            instant("kill", true, Effect::Destroy(Objects::Target(0))),
        );
    let s = plenty(s, P0).build();
    let shelinda = bf(&s, P0, &SHELINDA_YEVON_ACOLYTE);
    let giant = play(&s, P0, &HILL_GIANT, vec![]);
    let id = bf(&giant, P0, &HILL_GIANT);
    let shrunk = resolve_stack(&zero(&giant, "shrink", at(id)));
    assert_eq!((plus(&shrunk, id), plus(&shrunk, shelinda)), (1, 0));
    let gone = resolve_stack(&zero(&giant, "kill", at(id)));
    assert_eq!(plus(&gone, shelinda), 1);
    let memnite = play(&s, P0, &MEMNITE, vec![]);
    let gone = resolve_stack(&zero(&memnite, "kill", at(bf(&memnite, P0, &MEMNITE))));
    assert_eq!(plus(&gone, shelinda), 0);
}

// ----- Sin, Unending Cataclysm -------------------------------------------------

/// Sin cast with counters around, waiting for its choice as it enters.
fn sin_arriving() -> GameState {
    let s = Scenario::new()
        .hand(P0, &[SIN_UNENDING_CATACLYSM])
        .battlefield(P0, &[GRIZZLY_BEARS, MEMNITE, FOREST, GARRUK_WILDSPEAKER])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 2)
        .counters(P0, &GRIZZLY_BEARS, charge(), 1)
        .counters(P0, &FOREST, charge(), 1)
        .battlefield(P1, &[MIND_STONE, DOUBLING_SEASON])
        .counters(P1, &MIND_STONE, charge(), 3)
        .counters(P1, &DOUBLING_SEASON, charge(), 1);
    let s = plenty(s, P0).build();
    play(&s, P0, &SIN_UNENDING_CATACLYSM, vec![])
}

/// "Remove all counters from any number of artifacts, creatures, and
/// enchantments. Sin enters with X +1/+1 counters on it, where X is twice the
/// number of counters removed this way": anyone's, every kind; not a land's
/// or a planeswalker's.
#[test]
fn sin_absorbs_counters() {
    let s = sin_arriving();
    let Some(Decision::EnterChooseObject { candidates, .. }) = s.pending.clone() else {
        panic!("{:?}", s.pending);
    };
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let (stone, season) = (bf(&s, P1, &MIND_STONE), bf(&s, P1, &DOUBLING_SEASON));
    for (id, offered) in [
        (bears, true),
        (stone, true),
        (season, true),
        (bf(&s, P0, &FOREST), false),
        (bf(&s, P0, &GARRUK_WILDSPEAKER), false),
    ] {
        assert_eq!(candidates.contains(&id), offered);
    }
    let two = choose(&s, P0, vec![bears, stone]);
    let sin = bf(&two, P0, &SIN_UNENDING_CATACLYSM);
    assert_eq!((plus(&two, sin), pt(&two, sin)), (12, (17, 17)));
    assert!(two.object(bears).unwrap().counters.is_empty());
    assert!(two.object(stone).unwrap().counters.is_empty());
    assert_eq!(two.object(season).unwrap().counter(&charge()), 1);

    let none = choose(&s, P0, vec![]);
    let sin = bf(&none, P0, &SIN_UNENDING_CATACLYSM);
    assert_eq!((plus(&none, sin), pt(&none, sin)), (0, (5, 5)));
    assert_eq!(plus(&none, bears), 2);
}

/// "When Sin dies, put its counters on target creature you control, then
/// shuffle this card into its owner's library": every kind (its ruling), and
/// nothing at all if the target is gone.
#[test]
fn sin_passes_its_counters_on() {
    let kill = |name| instant(name, true, Effect::Destroy(Objects::Target(0)));
    let s = Scenario::new()
        .battlefield(P0, &[SIN_UNENDING_CATACLYSM, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .counters(P0, &SIN_UNENDING_CATACLYSM, CounterKind::PlusOnePlusOne, 4)
        .counters(P0, &SIN_UNENDING_CATACLYSM, charge(), 1)
        .library(P0, &[ISLAND; 3])
        .card_in_hand(P0, kill("kill"))
        .card_in_hand(P0, kill("kill again"))
        .build();
    let s = zero(&s, "kill", at(bf(&s, P0, &SIN_UNENDING_CATACLYSM)));
    let theirs = GameAction::ChooseTargets {
        player: P0,
        targets: at(bf(&s, P1, &BEAR_CUB)),
    };
    assert!(apply(&s, theirs, &ApplyFlags::NONE).is_err());
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, at(bears))
    } else {
        s
    };
    let done = resolve_top(&s);
    assert_eq!(plus(&done, bears), 4);
    assert_eq!(done.object(bears).unwrap().counter(&charge()), 1);
    assert_eq!(done.player(P0).library.len(), 4);
    assert!(find_in_library(&done, P0, &SIN_UNENDING_CATACLYSM).is_some());

    let gone = resolve_stack(&zero(&s, "kill again", at(bears)));
    yard(&gone, P0, &SIN_UNENDING_CATACLYSM);
}

/// The counters it enters with are doubled like any others (rule 614.1c).
#[test]
fn sin_enters_with_doubled_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[DOUBLING_SEASON, GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 2)
        .hand(P0, &[SIN_UNENDING_CATACLYSM]);
    let s = plenty(s, P0).build();
    let s = play(&s, P0, &SIN_UNENDING_CATACLYSM, vec![]);
    let s = choose(&s, P0, vec![bf(&s, P0, &GRIZZLY_BEARS)]);
    assert_eq!(plus(&s, bf(&s, P0, &SIN_UNENDING_CATACLYSM)), 8);
}

/// "Shuffle this card": not once it has left the graveyard (rule 400.7), but
/// its counters are still put on the target.
#[test]
fn sin_exiled_from_the_graveyard_stays_there() {
    let s = Scenario::new()
        .battlefield(P0, &[SIN_UNENDING_CATACLYSM, GRIZZLY_BEARS])
        .counters(P0, &SIN_UNENDING_CATACLYSM, CounterKind::PlusOnePlusOne, 4)
        .library(P0, &[ISLAND; 3])
        .card_in_hand(P0, kill())
        .card_in_hand(P0, purge())
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = zero(&s, "kill", at(bf(&s, P0, &SIN_UNENDING_CATACLYSM)));
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, at(bears))
    } else {
        s
    };
    let s = resolve_stack(&zero(&s, "purge", vec![]));
    assert_eq!(plus(&s, bears), 4);
    exiled(&s, &SIN_UNENDING_CATACLYSM);
}

// ----- Squall, Gunblade Duelist ------------------------------------------------

/// Squall cast with `number` chosen, then P0's next turn's attack declared
/// with `attackers`.
fn squall_attacks(number: usize, attackers: &[OracleId]) -> GameState {
    let kill = instant("kill", true, Effect::Destroy(Objects::Target(0)));
    let grow = instant(
        "grow",
        true,
        Effect::Pump {
            what: Objects::Target(0),
            power: 4.into(),
            toughness: 4.into(),
        },
    );
    let s = Scenario::new()
        .hand(P0, &[SQUALL_GUNBLADE_DUELIST])
        .card_in_hand(P0, kill)
        .card_in_hand(P0, grow)
        .battlefield(P0, &[HILL_GIANT, SERRA_ANGEL])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5);
    let s = plenty(s, P0).build();
    let s = option(&play(&s, P0, &SQUALL_GUNBLADE_DUELIST, vec![]), P0, number);
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let ids: Vec<ObjectId> = attackers.iter().map(|c| bf(&s, P0, c)).collect();
    attack(&s, P0, &ids, P1)
}

/// "If any of those creatures have power or toughness equal to the chosen
/// number, Squall deals damage equal to its power to defending player."
#[test]
fn squall_strikes_for_the_chosen_number() {
    let cases: [(usize, &[OracleId], bool); 7] = [
        (3, &[HILL_GIANT], true),
        (3, &[HILL_GIANT, SQUALL_GUNBLADE_DUELIST], true),
        (2, &[SQUALL_GUNBLADE_DUELIST], true),
        (4, &[SERRA_ANGEL, HILL_GIANT], true),
        (4, &[HILL_GIANT], false),
        (3, &[SERRA_ANGEL], false),
        (0, &[HILL_GIANT, SERRA_ANGEL], false),
    ];
    for (number, attackers, hits) in cases {
        let s = squall_attacks(number, attackers);
        assert_eq!(s.stack.len(), usize::from(hits), "{number} {attackers:?}");
        if hits {
            assert_eq!(resolve_top(&s).player(P1).life, 17);
        }
    }
}

/// Its rulings: checked again as it resolves; an attacker that left, and
/// Squall's own power if it left, as they last were.
#[test]
fn squall_checks_again_as_it_resolves() {
    let s = squall_attacks(3, &[HILL_GIANT]);
    let giant = bf(&s, P0, &HILL_GIANT);
    let grown = resolve_stack(&zero(&s, "grow", at(giant)));
    assert_eq!(grown.player(P1).life, 20, "7/7 now");
    let dead = resolve_stack(&zero(&s, "kill", at(giant)));
    assert_eq!(dead.player(P1).life, 17, "3/3 as it last was");
    let squall = bf(&s, P0, &SQUALL_GUNBLADE_DUELIST);
    let s = zero(&s, "grow", at(squall));
    let gone = resolve_stack(&zero(&s, "kill", at(squall)));
    assert_eq!(gone.player(P1).life, 20 - 7);
}

/// Creatures attacking a planeswalker don't attack the opponent.
#[test]
fn squall_ignores_attacks_on_planeswalkers() {
    let s = Scenario::new()
        .hand(P0, &[SQUALL_GUNBLADE_DUELIST])
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GARRUK_WILDSPEAKER]);
    let s = plenty(s, P0).build();
    let s = option(&play(&s, P0, &SQUALL_GUNBLADE_DUELIST, vec![]), P0, 3);
    let s = to_declare_attackers(&s);
    let (giant, garruk) = (bf(&s, P0, &HILL_GIANT), bf(&s, P1, &GARRUK_WILDSPEAKER));
    let attackers = vec![AttackDeclaration {
        attacker: giant,
        target: AttackTarget::Planeswalker(garruk),
    }];
    let s = act(&s, GameAction::declare_attackers(P0, attackers).build());
    assert!(s.stack.is_empty());
}

// ----- Terra, Herald of Hope ---------------------------------------------------

/// "At the beginning of combat on your turn, mill two cards. Terra gains
/// flying until end of turn."
#[test]
fn terra_mills_two_and_flies() {
    let s = Scenario::new()
        .battlefield(P0, &[TERRA_HERALD_OF_HOPE])
        .library(P0, &[ISLAND; 3])
        .build();
    let terra = bf(&s, P0, &TERRA_HERALD_OF_HOPE);
    let s = resolve_top(&to_combat(&s));
    assert_eq!(
        (s.player(P0).library.len(), s.player(P0).graveyard.len()),
        (1, 2)
    );
    assert!(s.has_keyword(terra, Keyword::Flying));
    let s = advance_until(&s, |s| s.turn.number == 2 && s.priority.is_some());
    assert!(!s.has_keyword(terra, Keyword::Flying));
}

/// "You may pay {2}. When you do, return target creature card with power 3 or
/// less from your graveyard to the battlefield tapped": the target is chosen
/// once it's paid (its ruling).
#[test]
fn terra_raises_a_creature_for_two() {
    let s = Scenario::new()
        .battlefield(P0, &[TERRA_HERALD_OF_HOPE, SWAMP, SWAMP])
        .graveyard(P0, &[HILL_GIANT, SERRA_ANGEL, SOL_RING])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .library(P0, &[ISLAND; 3])
        .build();
    let terra = bf(&s, P0, &TERRA_HERALD_OF_HOPE);
    let s = to_damage(&attack(&to_declare_attackers(&s), P0, &[terra], P1));
    assert!(s.pending.is_none(), "no target yet");
    let s = resolve_top(&s);
    let no = pay(&s, P0, None);
    assert!(no.stack.is_empty() && no.pending.is_none());
    let s = pay(&s, P0, Some(Payment::tap(&named(&s, P0, "Swamp"))));
    for wrong in [
        yard(&s, P0, &SERRA_ANGEL),
        yard(&s, P0, &SOL_RING),
        yard(&s, P1, &GRIZZLY_BEARS),
    ] {
        let action = GameAction::ChooseTargets {
            player: P0,
            targets: at(wrong),
        };
        assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
    }
    let giant = yard(&s, P0, &HILL_GIANT);
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, at(giant))
    } else {
        s
    };
    let s = resolve_top(&s);
    assert!(s.object(bf(&s, P0, &HILL_GIANT)).unwrap().tapped);
}

// ----- The Destined Warrior ----------------------------------------------------

/// "Cleric, Rogue, Warrior, and Wizard spells you cast cost {1} less to cast":
/// once each (its ruling), generic mana only.
#[test]
fn the_destined_warrior_makes_party_spells_cheaper() {
    let cast = |name, types: &'static [&'static str], cost| {
        CardDefinition::creature(OracleId::new(name), name, cost, types, 1, 1)
    };
    let s = Scenario::new()
        .battlefield(P0, &[THE_DESTINED_WARRIOR])
        .battlefield(P0, &[ISLAND; 4])
        .card_in_hand(P0, cast("one", &["Wizard"], "{2}{U}"))
        .card_in_hand(P0, cast("two", &["Cleric", "Rogue"], "{2}{U}"))
        .card_in_hand(P0, cast("coloured", &["Warrior"], "{U}"))
        .card_in_hand(P0, cast("none", &["Bear"], "{2}{U}"))
        .build();
    for (name, needed) in [("one", 2), ("two", 2), ("coloured", 1), ("none", 3)] {
        let card = s.find_in_hand(P0, &OracleId::new(name)).unwrap();
        assert_eq!(lands_needed(&s, card, vec![], false), needed, "{name}");
    }
}

/// "Creatures you control get +1/+0 until end of turn. If you have a full
/// party, creatures you control get +3/+0 until end of turn instead."
#[test]
fn the_destined_warrior_rallies_the_party() {
    let member = |name, types: &'static [&'static str]| {
        CardDefinition::creature(OracleId::new(name), name, "{1}", types, 1, 1)
    };
    for (last, bonus) in [("Wizard", 3), ("Rogue", 1)] {
        let s = Scenario::new()
            .battlefield(P0, &[THE_DESTINED_WARRIOR])
            .permanent(P0, member("a", &["Cleric"]))
            .permanent(P0, member("b", &["Rogue", "Cleric"]))
            .permanent(
                P0,
                if last == "Wizard" {
                    member("c", &["Wizard"])
                } else {
                    member("c", &["Rogue"])
                },
            )
            .battlefield(P1, &[GRIZZLY_BEARS])
            .build();
        let warrior = bf(&s, P0, &THE_DESTINED_WARRIOR);
        let s = resolve_top(&to_combat(&s));
        assert_eq!(pt(&s, warrior), (3 + bonus, 3));
        assert_eq!(pt(&s, named(&s, P0, "b")[0]), (1 + bonus, 1));
        assert_eq!(pt(&s, bf(&s, P1, &GRIZZLY_BEARS)), (2, 2));
    }
}

// ----- Tidus, Yuna's Guardian --------------------------------------------------

/// "You may move a counter from target creature you control onto a second
/// target creature you control": one, of a kind chosen.
#[test]
fn tidus_moves_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[TIDUS_YUNAS_GUARDIAN, GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 2)
        .counters(P0, &GRIZZLY_BEARS, charge(), 1)
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let (tidus, bears) = (
        bf(&s, P0, &TIDUS_YUNAS_GUARDIAN),
        bf(&s, P0, &GRIZZLY_BEARS),
    );
    let s = to_combat(&s);
    for second in [bears, bf(&s, P1, &BEAR_CUB)] {
        let targets = vec![Target::Object(bears), Target::Object(second)];
        let action = GameAction::ChooseTargets {
            player: P0,
            targets,
        };
        assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
    }
    let s = choose_targets(&s, P0, vec![Target::Object(bears), Target::Object(tidus)]);
    let s = resolve_top(&s);
    let no = option(&s, P0, 0);
    assert_eq!((plus(&no, bears), plus(&no, tidus)), (2, 0));
    let s = option(&s, P0, 1);
    let mut kinds = 0;
    for i in 0..2 {
        let s = option(&s, P0, i);
        let count = |id| {
            let o = s.object(id).unwrap();
            (
                o.counter(&CounterKind::PlusOnePlusOne),
                o.counter(&charge()),
            )
        };
        assert!([((1, 1), (1, 0)), ((2, 0), (0, 1))].contains(&(count(bears), count(tidus))));
        kinds += count(tidus).0;
    }
    assert_eq!(kinds, 1, "either kind");
}

/// "Whenever one or more creatures you control with counters on them deal
/// combat damage to a player, you may draw a card and proliferate. Do this
/// only once each turn."
#[test]
fn tidus_cheers_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[TIDUS_YUNAS_GUARDIAN, GRIZZLY_BEARS, BOROS_SWIFTBLADE])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .counters(P0, &BOROS_SWIFTBLADE, CounterKind::PlusOnePlusOne, 1)
        .library(P0, &[ISLAND; 5])
        .build();
    let [tidus, bears, blade] =
        [TIDUS_YUNAS_GUARDIAN, GRIZZLY_BEARS, BOROS_SWIFTBLADE].map(|c| bf(&s, P0, &c));
    let s = choose_targets(
        &to_combat(&s),
        P0,
        vec![Target::Object(bears), Target::Object(tidus)],
    );
    let s = option(&resolve_top(&s), P0, 0);
    let attacking = |who: &[ObjectId]| {
        let s = attack(&to_declare_attackers(&s), P0, who, P1);
        advance_until(&s, |s| {
            !s.stack.is_empty() || s.turn.step == Step::PostcombatMain
        })
    };
    assert!(attacking(&[tidus]).stack.is_empty(), "no counters on it");
    let both = attacking(&[bears, blade]);
    assert_eq!(
        (both.turn.step, both.stack.len()),
        (Step::FirstStrikeCombatDamage, 1)
    );
    let damage = |s: &GameState| {
        advance_until(s, |s| {
            s.turn.step == Step::CombatDamage && s.priority.is_some()
        })
    };
    // Declined in the first damage step, it triggers in the second: once for
    // both creatures.
    let no = damage(&option(&resolve_top(&both), P0, 0));
    assert_eq!(no.stack.len(), 1);
    let yes = option(&resolve_top(&both), P0, 1);
    assert_eq!(yes.player(P0).hand.len(), 1);
    let yes = choose_targets(&yes, P0, at(bears));
    assert_eq!((plus(&yes, bears), plus(&yes, blade)), (2, 1));
    assert!(damage(&yes).stack.is_empty(), "done this turn");
}

// ----- Wakka, Devoted Guardian -------------------------------------------------

/// "Destroy up to one target artifact that player controls and put a +1/+1
/// counter on Wakka"; "if a counter was put on Wakka this turn, put a +1/+1
/// counter on each other creature you control."
#[test]
fn wakka_scores_and_the_team_grows() {
    let s = Scenario::new()
        .battlefield(P0, &[WAKKA_DEVOTED_GUARDIAN, GRIZZLY_BEARS, SOL_RING])
        .battlefield(P1, &[MIND_STONE, BEAR_CUB])
        .card_in_hand(
            P0,
            instant(
                "smash",
                false,
                Effect::Destroy(Objects::Matching(
                    ObjectFilter::permanent().with_type(CardType::Artifact),
                )),
            ),
        )
        .card_in_hand(
            P0,
            instant("kill", true, Effect::Destroy(Objects::Target(0))),
        )
        .build();
    let (wakka, bears) = (
        bf(&s, P0, &WAKKA_DEVOTED_GUARDIAN),
        bf(&s, P0, &GRIZZLY_BEARS),
    );
    assert!(to_end(&s).stack.is_empty(), "no counter this turn");
    let hit = to_damage(&attack(&to_declare_attackers(&s), P0, &[wakka], P1));
    let mine = GameAction::ChooseTargets {
        player: P0,
        targets: at(bf(&s, P0, &SOL_RING)),
    };
    assert!(apply(&hit, mine, &ApplyFlags::NONE).is_err());
    let stone = bf(&hit, P1, &MIND_STONE);
    let targeted = choose_targets(&hit, P0, at(stone));
    let s = resolve_top(&targeted);
    yard(&s, P1, &MIND_STONE);
    assert_eq!(plus(&s, wakka), 1);
    let end = to_end(&s);
    let s = resolve_top(&end);
    assert_eq!((plus(&s, wakka), plus(&s, bears)), (1, 1));
    assert_eq!(plus(&s, bf(&s, P1, &BEAR_CUB)), 0);
    // A counter was still put on it if it's gone by then.
    let s = resolve_stack(&zero(&end, "kill", at(wakka)));
    assert_eq!(plus(&s, bears), 1);

    // No target: the counter all the same.
    let none = resolve_top(&choose_targets(&hit, P0, vec![Target::Unchosen]));
    assert_eq!(plus(&none, wakka), 1);
    assert!(none.object(stone).unwrap().is_on_battlefield());
    // An illegal target: nothing (its ruling).
    let gone = resolve_stack(&zero(&targeted, "smash", vec![]));
    assert_eq!(plus(&gone, wakka), 0);
    assert!(to_end(&gone).stack.is_empty());
}

/// A counter Wakka entered with was put on him this turn (rule 122.6).
#[test]
fn wakka_counts_the_counters_he_entered_with() {
    let s = Scenario::new()
        .battlefield(P0, &[YUNA_GRAND_SUMMONER])
        .hand(P0, &[WAKKA_DEVOTED_GUARDIAN]);
    let s = plenty(s, P0).build();
    let yuna = bf(&s, P0, &YUNA_GRAND_SUMMONER);
    let i = ability_index(&s, yuna, "Grand Summon");
    let s = activate_for_mana(&s, P0, yuna, i, Payment::default(), ManaType::Red).unwrap();
    let from_pool = Payment::from_pool();
    let s = resolve_stack(&cast(&s, P0, &WAKKA_DEVOTED_GUARDIAN, vec![], from_pool));
    assert_eq!(plus(&s, bf(&s, P0, &WAKKA_DEVOTED_GUARDIAN)), 2);
    let s = resolve_stack(&to_end(&s));
    assert_eq!(plus(&s, yuna), 1);
}

// ----- Y'shtola, Night's Blessed -----------------------------------------------

/// "Whenever you cast a noncreature spell with mana value 3 or greater,
/// Y'shtola deals 2 damage to each opponent and you gain 2 life", X included.
#[test]
fn yshtola_punishes_with_bigger_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[YSHTOLA_NIGHTS_BLESSED])
        .hand(P0, &[MIND_STONE, HILL_GIANT, BLAZE, LAVA_AXE]);
    let s = plenty(s, P0).build();
    for (card, triggers) in [(MIND_STONE, 0), (HILL_GIANT, 0)] {
        let s = cast(&s, P0, &card, vec![], Payment::from_pool());
        assert_eq!(s.stack.len(), 1 + triggers);
    }
    for (x, triggers) in [(1, 0), (2, 1)] {
        let blaze = GameAction::cast(P0, s.find_in_hand(P0, &BLAZE).unwrap())
            .targets(vec![Target::Player(P0)])
            .x(x)
            .payment(Payment::from_pool())
            .build();
        assert_eq!(act(&s, blaze).stack.len(), 1 + triggers);
    }
    let s = cast(
        &s,
        P0,
        &LAVA_AXE,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (22, 18));
}

/// "At the beginning of each end step, if a player lost 4 or more life this
/// turn, you draw a card": any one player's total, on either turn, life paid
/// or lost; not the two players' losses together.
#[test]
fn yshtola_draws_when_someone_lost_four() {
    let lose = |name: &'static str, player: PlayerRef, n: i32| {
        instant(
            name,
            false,
            Effect::LoseLife {
                player,
                amount: n.into(),
            },
        )
    };
    let s = Scenario::new()
        .battlefield(P0, &[YSHTOLA_NIGHTS_BLESSED])
        .library(P0, &[ISLAND; 5])
        .library(P1, &[ISLAND; 5])
        .card_in_hand(P0, lose("mine", PlayerRef::Controller, 2))
        .card_in_hand(P0, lose("mine too", PlayerRef::Controller, 2))
        .card_in_hand(P0, lose("theirs", PlayerRef::EachOpponent, 3))
        .card_in_hand(P0, lose("theirs too", PlayerRef::EachOpponent, 1))
        .build();
    let after = |names: &[&str]| {
        names
            .iter()
            .fold(s.clone(), |s, name| zero(&s, name, vec![]))
    };
    assert!(to_end(&after(&["mine", "theirs"])).stack.is_empty());
    for names in [["mine", "mine too"], ["theirs", "theirs too"]] {
        let s = to_end(&after(&names));
        assert_eq!(s.stack.len(), 1);
        let drawn = resolve_top(&s);
        assert_eq!(drawn.player(P0).hand.len(), s.player(P0).hand.len() + 1);
    }
    // The opponent's end step, for that turn's losses.
    let theirs = advance_until(&after(&["mine"]), |s| {
        s.turn.number == 2 && s.priority == Some(P0)
    });
    let quiet = advance_until(&theirs, |s| {
        s.turn.step == Step::End && s.priority.is_some()
    });
    assert!(quiet.stack.is_empty());
    let s = zero(&theirs, "theirs", vec![]);
    let s = zero(&act(&s, GameAction::pass(P1)), "theirs too", vec![]);
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    assert_eq!((s.turn.number, s.stack.len()), (2, 1));
}

// ----- Yuna, Grand Summoner ----------------------------------------------------

/// "{T}: Add one mana of any color. When you next cast a creature spell this
/// turn, that creature enters with two additional +1/+1 counters on it."
#[test]
fn yuna_summons_a_bigger_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[YUNA_GRAND_SUMMONER, MOUNTAIN])
        .hand(P0, &[SHOCK, MEMNITE, ORNITHOPTER])
        .build();
    let yuna = bf(&s, P0, &YUNA_GRAND_SUMMONER);
    let i = ability_index(&s, yuna, "Grand Summon");
    let s = activate_for_mana(&s, P0, yuna, i, Payment::default(), ManaType::Red).unwrap();
    assert!(s.stack.is_empty(), "a mana ability");
    // A noncreature spell doesn't use it up, and gets nothing.
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let s = cast(&s, P0, &MEMNITE, vec![], Payment::default());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_stack(&s);
    let memnite = bf(&s, P0, &MEMNITE);
    assert_eq!((plus(&s, memnite), pt(&s, memnite)), (2, (3, 3)));
    let s = play(&s, P0, &ORNITHOPTER, vec![]);
    assert_eq!(plus(&s, bf(&s, P0, &ORNITHOPTER)), 0, "the next one only");
}

/// "Whenever another permanent you control is put into a graveyard from the
/// battlefield, if it had one or more counters on it, you may put that number
/// of +1/+1 counters on target creature": counters of every kind, any
/// permanent.
#[test]
fn yuna_passes_on_the_counters() {
    let destroy = Effect::Destroy(Objects::Matching(
        ObjectFilter::permanent().with_type(CardType::Artifact),
    ));
    let s = Scenario::new()
        .battlefield(P0, &[YUNA_GRAND_SUMMONER, MEMNITE, MIND_STONE])
        .counters(P0, &YUNA_GRAND_SUMMONER, CounterKind::PlusOnePlusOne, 1)
        .counters(P0, &MIND_STONE, charge(), 2)
        .counters(P0, &MIND_STONE, CounterKind::PlusOnePlusOne, 1)
        .battlefield(P1, &[SOL_RING, BEAR_CUB])
        .counters(P1, &SOL_RING, charge(), 2)
        .card_in_hand(P0, instant("smash", false, destroy))
        .card_in_hand(
            P0,
            instant("kill", true, Effect::Destroy(Objects::Target(0))),
        )
        .build();
    let yuna = bf(&s, P0, &YUNA_GRAND_SUMMONER);
    let itself = zero(&s, "kill", at(yuna));
    assert!(
        itself.stack.is_empty() && itself.pending.is_none(),
        "another"
    );
    // The Memnite had none and the Sol Ring was the opponent's: one trigger.
    let s = zero(&s, "smash", vec![]);
    let cub = bf(&s, P1, &BEAR_CUB);
    let s = choose_targets(&s, P0, at(cub));
    assert!(s.pending.is_none());
    let s = resolve_top(&s);
    assert!(option(&s, P0, 0).object(cub).unwrap().counters.is_empty());
    let s = option(&s, P0, 1);
    assert_eq!(plus(&s, cub), 3);
}

/// Draw Arcanum: "Look at the top card of your library. You may exile it face
/// down." Play Arcanum: "Until end of turn, you may play cards exiled with
/// Urianger Augurelt. Spells you cast this way cost {2} less to cast", and
/// "Whenever you play a land from exile or cast a spell from exile, you gain 2
/// life."
#[test]
fn urianger_exiles_cards_and_plays_them_for_less() {
    let untapped = |s: &GameState, id: ObjectId| {
        let mut s = s.clone();
        s.object_mut(id).unwrap().tapped = false;
        s
    };
    let s = Scenario::new()
        .battlefield(P0, &[URIANGER_AUGURELT])
        .library(P0, &[HILL_GIANT, FOREST, BEAR_CUB])
        .library(P1, &[FOREST])
        .mana(P0, ManaType::Red, 2)
        .build();
    let urianger = bf(&s, P0, &URIANGER_AUGURELT);
    let draw = ability_index(&s, urianger, "Draw Arcanum");
    let play = ability_index(&s, urianger, "Play Arcanum");
    let arcanum = |s: &GameState, i| {
        let s = untapped(s, urianger);
        resolve_top(&activate(&s, P0, urianger, i, vec![], Payment::default()).unwrap())
    };
    let looking = arcanum(&s, draw);
    assert_prompt_readable("Urianger Augurelt", &looking);
    let kept = choose(&looking, P0, vec![]);
    assert_eq!(kept.player(P0).library, s.player(P0).library, "may");
    let top = |s: &GameState| s.player(P0).library[0];
    let s = choose(&looking, P0, vec![top(&looking)]);
    let giant = exiled(&s, &HILL_GIANT);
    assert!(s.object(giant).unwrap().face_down);
    assert!(s.visible_to(giant, P0) && !s.visible_to(giant, P1));
    let s = arcanum(&s, draw);
    let s = choose(&s, P0, vec![top(&s)]);
    let forest = exiled(&s, &FOREST);
    // Nothing may be played until Play Arcanum, and only this turn.
    let cast_it = |s: &GameState| cast_from(s, P0, giant, vec![], Payment::from_pool());
    assert!(cast_it(&s).is_err());
    let s = arcanum(&s, play);
    let s = cast_it(&s).expect("{3}{R} is {1}{R}");
    assert_eq!(s.stack.len(), 2, "its trigger");
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.stack.len()), (22, 1));
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    let land = |s: &GameState| {
        apply(
            s,
            GameAction::play_land(P0, forest).build(),
            &ApplyFlags::default(),
        )
    };
    let played = resolve_stack(&land(&s).unwrap());
    assert!(played.find_on_battlefield(P0, &FOREST).is_some());
    assert_eq!(played.player(P0).life, 24);
    let later = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    assert!(land(&later).is_err(), "until end of turn");
}

/// Paying for a creature spell with Yuna's mana, it's the next one cast: the
/// ability resolved before the spell became cast (rules 601.2g, 601.2i).
#[test]
fn yuna_helps_the_creature_her_mana_pays_for() {
    let s = Scenario::new()
        .battlefield(P0, &[YUNA_GRAND_SUMMONER, FOREST])
        .hand(P0, &[GRIZZLY_BEARS])
        .build();
    let yuna = bf(&s, P0, &YUNA_GRAND_SUMMONER);
    let i = ability_index(&s, yuna, "Grand Summon");
    let mut payment = Payment::tap(&[bf(&s, P0, &FOREST)]);
    let hers = ManaSource::new(yuna, i, Some(ManaType::Green));
    payment.mana_sources.push(hers);
    let s = resolve_stack(&cast(&s, P0, &GRIZZLY_BEARS, vec![], payment));
    assert_eq!(plus(&s, bf(&s, P0, &GRIZZLY_BEARS)), 2);
}

/// Locke's ruling: "If you cast a spell from among the milled cards using
/// another permission, Locke's effect doesn't apply. You can cast another
/// spell from among the milled cards using the permission granted by Locke's
/// last ability."
#[test]
fn locke_flashback_isnt_his_permission() {
    let s = Scenario::new()
        .battlefield(P0, &[LOCKE_TREASURE_HUNTER, VEDALKEN_ORRERY, MOUNTAIN])
        .battlefield(P0, &[ISLAND; 3])
        .library(P0, &[THINK_TWICE, ISLAND, ISLAND])
        .library(P1, &[SHOCK, ISLAND])
        .build();
    let locke = bf(&s, P0, &LOCKE_TREASURE_HUNTER);
    let s = resolve_top(&attack(&to_declare_attackers(&s), P0, &[locke], P1));
    let flashback = Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::tap(&named(&s, P0, "Island"))
    };
    let twice = yard(&s, P0, &THINK_TWICE);
    let s = resolve_top(&cast_from(&s, P0, twice, vec![], flashback).unwrap());
    let shock = yard(&s, P1, &SHOCK);
    let pay = Payment::tap(&[bf(&s, P0, &MOUNTAIN)]);
    assert!(cast_from(&s, P0, shock, vec![Target::Player(P1)], pay).is_ok());
}

/// Gravecrawler's own "you may cast this card from your graveyard" doesn't
/// use up Banon's "once during each of your turns".
#[test]
fn banon_unused_by_a_card_that_casts_itself() {
    let s = Scenario::new()
        .battlefield(P0, &[BANON_THE_RETURNERS_LEADER, ZOMBIE_GOLIATH])
        .graveyard_this_turn(P0, &[GRAVECRAWLER, GRIZZLY_BEARS]);
    let s = plenty(s, P0).build();
    let crawler = yard(&s, P0, &GRAVECRAWLER);
    let s = cast_from(&s, P0, crawler, vec![], Payment::from_pool()).unwrap();
    let s = resolve_stack(&s);
    let bears = yard(&s, P0, &GRIZZLY_BEARS);
    assert!(cast_from(&s, P0, bears, vec![], Payment::from_pool()).is_ok());
}

/// "Do this only once each turn" with two triggers on the stack, their source
/// gone: the second does nothing once the first was done.
#[test]
fn krile_gone_returns_only_one_card() {
    let two = |name: &'static str| {
        CardDefinition::instant(OracleId::new(name), name, "{2}").spell(vec![], Effect::seq(vec![]))
    };
    let s = Scenario::new()
        .battlefield(P0, &[KRILE_BALDESION])
        .graveyard(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .card_in_hand(P0, kill())
        .card_in_hand(P0, two("one"))
        .card_in_hand(P0, two("other"));
    let mut s = plenty(s, P0).build();
    let krile = bf(&s, P0, &KRILE_BALDESION);
    for (spell, card) in [("one", GRIZZLY_BEARS), ("other", BEAR_CUB)] {
        let target = at(yard(&s, P0, &card));
        let spell = OracleId::new(spell);
        s = choose_targets(
            &cast(&s, P0, &spell, vec![], Payment::from_pool()),
            P0,
            target,
        );
    }
    let s = resolve_top(&respond(&s, "kill", krile));
    let s = resolve_top(&option(&resolve_top(&s), P0, 1));
    let s = resolve_top(&s);
    assert!(s.pending.is_none(), "already done this turn");
}

/// "Draw a card for each kind of counter on it", the creature gone before the
/// trigger resolves (rule 608.2h): as it last was.
#[test]
fn blitzball_stadium_counts_the_kinds_a_dead_creature_had() {
    let s = Scenario::new()
        .battlefield(P0, &[BLITZBALL_STADIUM, BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 2)
        .counters(P0, &BEAR_CUB, charge(), 1)
        .card_in_hand(P0, kill())
        .unknown_library(P0, 5);
    let s = plenty(s, P0).build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&use_ability(&s, P0, &BLITZBALL_STADIUM, "Goal", at(cub)).unwrap());
    let s = to_damage(&attack(&to_declare_attackers(&s), P0, &[cub], P1));
    let s = resolve_stack(&zero(&s, "kill", at(cub)));
    assert_eq!(s.player(P0).hand.len(), 2);
}

// ----- Garland, Royal Kidnapper ------------------------------------------------

fn crown(name: &str, who: PlayerRef) -> CardDefinition {
    instant(name, false, Effect::become_monarch(who))
}

/// Garland resolves and P1 becomes the monarch: his second ability is asking
/// for its target.
fn garland_crowns() -> GameState {
    let s = Scenario::new()
        .hand(P0, &[GARLAND_ROYAL_KIDNAPPER])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .card_in_hand(P0, crown("mine", PlayerRef::Controller))
        .card_in_hand(P0, crown("theirs", PlayerRef::EachOpponent));
    let s = plenty(s, P0).build();
    let s = play(&s, P0, &GARLAND_ROYAL_KIDNAPPER, vec![]);
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!(s.monarch, Some(P1));
    s
}

/// "Whenever an opponent becomes the monarch, gain control of target creature
/// that player controls for as long as they're the monarch. Creatures you
/// control but don't own get +2/+2 and can't be sacrificed."
#[test]
fn garland_borrows_from_the_monarch() {
    let s = garland_crowns();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let wrong = GameAction::ChooseTargets {
        player: P0,
        targets: at(bf(&s, P0, &BEAR_CUB)),
    };
    assert!(apply(&s, wrong, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&choose_targets(&s, P0, at(bears)));
    assert_eq!(s.object(bears).unwrap().controller, P0);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    assert_eq!(s.power(bf(&s, P0, &BEAR_CUB)), Some(2), "you own it");
    // It can't be sacrificed.
    let edict = Effect::PlayerSacrifices {
        player: PlayerRef::Controller,
        filter: ObjectFilter::creature().you_control(),
        count: 9.into(),
    };
    let s2 = Scenario::new()
        .card_in_hand(P0, instant("edict", false, edict))
        .add_to(&s);
    let s2 = zero(&s2, "edict", vec![]);
    assert_eq!(s2.permanents_controlled_by(P0), vec![bears]);
    // The effect ends as another player becomes the monarch, for good.
    let s = zero(&s, "mine", vec![]);
    assert_eq!(s.object(bears).unwrap().controller, P1);
    assert_eq!(s.power(bears), Some(2));
    let s = zero(&s, "theirs", vec![]);
    assert_eq!(s.object(bears).unwrap().controller, P1);
}

/// His ruling: "if that opponent stops being the monarch before it resolves,
/// you won't gain control of the target creature at all."
#[test]
fn garland_too_late() {
    let s = garland_crowns();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = choose_targets(&s, P0, at(bears));
    let s = resolve_stack(&zero(&s, "mine", vec![]));
    assert_eq!(s.object(bears).unwrap().controller, P1);
}

// ----- Tifa, Martial Artist ----------------------------------------------------

/// Tifa's power is `extra` more than 5 (with melee) as she and a Bear Cub hit
/// P1 on `active`'s turn; what follows the damage has resolved.
fn tifa_hits(extra: i32) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[TIFA_MARTIAL_ARTIST, BEAR_CUB])
        .card_in_hand(P0, instant("grow", true, Effect::pump(0, extra, 0)))
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let tifa = bf(&s, P0, &TIFA_MARTIAL_ARTIST);
    let s = zero(&s, "grow", at(tifa));
    let both = [tifa, bf(&s, P0, &BEAR_CUB)];
    let s = resolve_stack(&attack(&to_declare_attackers(&s), P0, &both, P1));
    assert_eq!(s.power(tifa), Some(5 + extra), "melee");
    to_damage(&s)
}

/// "Whenever one or more creatures you control with power 7 or greater deal
/// combat damage to a player, untap all creatures you control. If it's the
/// first combat phase of your turn, there is an additional combat phase after
/// this phase."
#[test]
fn tifa_strikes_again_with_seven_power() {
    let s = tifa_hits(1);
    assert!(s.stack.is_empty(), "power 6");
    let s = tifa_hits(2);
    assert_eq!(s.stack.len(), 1, "power 7, once");
    let s = resolve_top(&s);
    let both = [bf(&s, P0, &TIFA_MARTIAL_ARTIST), bf(&s, P0, &BEAR_CUB)];
    assert!(both.iter().all(|id| !s.object(*id).unwrap().tapped));
    // Straight to the next combat (her ruling), and only one more.
    let s = to_declare_attackers(&s);
    assert_eq!(s.turn.number, 1);
    let s = resolve_stack(&attack(&s, P0, &both, P1));
    let s = to_damage(&s);
    assert_eq!(s.stack.len(), 1, "power 8");
    let s = resolve_top(&s);
    assert!(both.iter().all(|id| !s.object(*id).unwrap().tapped));
    let s = advance_until(&s, |s| s.turn.step != Step::CombatDamage);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.turn.number, 1);
}
