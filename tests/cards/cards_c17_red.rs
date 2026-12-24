//! Commander 2017 (C17): red cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn creature(name: &str, types: &[&str], power: i32, toughness: i32) -> CardDefinition {
    let id = OracleId::new(format!("test-{name}"));
    CardDefinition::creature(id, name, "{0}", types, power, toughness)
}

fn named(s: &GameState, player: PlayerId, name: &str) -> ObjectId {
    s.find_on_battlefield_named(player, name)
        .unwrap_or_else(|| panic!("{name} isn't on {player:?}'s battlefield"))
}

/// Resolves everything on the stack, stopping at a decision.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Bloodsworn Steward: outside a Commander game nothing is a commander
/// (903.3), itself included.
#[test]
fn bloodsworn_steward_without_commanders() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOODSWORN_STEWARD, GRIZZLY_BEARS])
        .build();
    let (steward, bears) = (bf(&s, P0, &BLOODSWORN_STEWARD), bf(&s, P0, &GRIZZLY_BEARS));
    assert_eq!((pt(&s, steward), pt(&s, bears)), ((4, 4), (2, 2)));
    let haste = |id| s.has_keyword(id, Keyword::Haste);
    assert!(!haste(steward) && !haste(bears));
}

/// Bloodsworn Steward's text, as if every object were a commander: your
/// creatures only, itself too.
#[test]
fn bloodsworn_steward_with_commanders() {
    let s = Scenario::new()
        .permanent(P0, with_commanders(&BLOODSWORN_STEWARD))
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let steward = named(&s, P0, "Bloodsworn Steward");
    let (mine, theirs) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &GRIZZLY_BEARS));
    assert_eq!(
        [steward, mine, theirs].map(|id| pt(&s, id)),
        [(6, 6), (4, 4), (2, 2)]
    );
    assert!(s.has_keyword(mine, Keyword::Haste) && !s.has_keyword(theirs, Keyword::Haste));
}

/// Crimson Honor Guard's text, as if every permanent were a commander: the
/// player who controls one as the ability resolves is spared, the other
/// isn't.
#[test]
fn crimson_honor_guard_spares_a_player_with_a_commander() {
    let s = Scenario::new()
        .permanent(P0, with_commanders(&CRIMSON_HONOR_GUARD))
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&advance_until(&s, |s| s.turn.step == Step::End));
    assert_eq!(s.player(P0).life, 20);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::End);
    assert_eq!(s.stack.len(), 1);
    assert_eq!(resolve_top(&s).player(P1).life, 16);
}

/// Crimson Honor Guard: 4 damage to each player in their own end step, you
/// too: nobody controls a commander.
#[test]
fn crimson_honor_guard_burns_each_player() {
    let s = Scenario::new()
        .battlefield(P0, &[CRIMSON_HONOR_GUARD])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let end = |s: &GameState| advance_until(s, |s| s.turn.step == Step::End);
    let s = resolve_top(&end(&s));
    assert_eq!((s.player(P0).life, s.player(P1).life), (16, 20));
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    let s = resolve_top(&end(&s));
    assert_eq!((s.player(P0).life, s.player(P1).life), (16, 16));
}

/// Curse of Opulence: a Gold for you, and one for the opponent attacking
/// you under your own Curse; it's sacrificed for a mana of any color.
#[test]
fn curse_of_opulence_makes_gold() {
    let golds = |s: &GameState, player| {
        s.permanents()
            .filter(|o| o.controller == player && o.card.subtypes == ["Gold"])
            .count()
    };
    for (enchanted, attacker, made) in [(P1, P0, (1, 0)), (P0, P1, (1, 1))] {
        let s = Scenario::new()
            .hand(P0, &[CURSE_OF_OPULENCE])
            .mana(P0, ManaType::Red, 1)
            .permanent(attacker, creature("Ox", &["Ox"], 1, 1))
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build();
        let s = play(&s, P0, &CURSE_OF_OPULENCE, vec![Target::Player(enchanted)]);
        let s = advance_until(&s, |s| {
            s.pending == Some(Decision::DeclareAttackers { player: attacker })
        });
        let ox = named(&s, attacker, "Ox");
        let s = resolve_top(&attack(&s, attacker, &[ox], enchanted));
        assert_eq!((golds(&s, P0), golds(&s, P1)), made);
        let gold = |o: &&GameObject| o.controller == P0 && o.card.subtypes == ["Gold"];
        let gold = s.permanents().find(gold).unwrap().id;
        let s = if s.priority == Some(P0) {
            s
        } else {
            act(&s, GameAction::pass(P1))
        };
        let s = activate_for_mana(&s, P0, gold, 0, Payment::default(), ManaType::Blue).unwrap();
        assert_eq!(golds(&s, P0), 0);
        assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
    }
}

/// Izzet Chemister: only cards it exiled are cast, any number of them, free
/// and as the ability resolves (a sorcery too), each going on the stack
/// after the last.
#[test]
fn izzet_chemister_casts_what_it_exiled() {
    let sorcery = CardDefinition::sorcery(OracleId::new("test-feast"), "Feast", "{5}")
        .spell(vec![], Effect::gain_life(3));
    let s = Scenario::new()
        .battlefield(P0, &[IZZET_CHEMISTER])
        .graveyard(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .graveyard(P1, &[LIGHTNING_BOLT])
        .card_in_graveyard(P0, sorcery)
        .mana(P0, ManaType::Red, 4)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let keep = |s: &GameState, player, card: &OracleId| {
        let card = s.find_in_graveyard(player, card).unwrap();
        use_ability(
            s,
            P0,
            &IZZET_CHEMISTER,
            "Exile target instant",
            vec![Target::Object(card)],
        )
    };
    assert!(keep(&s, P0, &GRIZZLY_BEARS).is_err());
    assert!(keep(&s, P1, &LIGHTNING_BOLT).is_err(), "not your graveyard");
    let s = resolve_top(&keep(&s, P0, &LIGHTNING_BOLT).unwrap());
    let next = |s: &GameState, turn| {
        let s = advance_until(s, |s| {
            s.turn.number == turn && s.turn.step == Step::PrecombatMain && s.priority == Some(P0)
        });
        Scenario::new().mana(P0, ManaType::Red, 4).add_to(&s)
    };
    let s = next(&s, 3);
    let s = resolve_top(&keep(&s, P0, &OracleId::new("test-feast")).unwrap());
    let s = next(&s, 5);
    let s = use_ability(&s, P0, &IZZET_CHEMISTER, "Sacrifice this", vec![]).unwrap();
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CastAnyOf { cards, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected the cards to cast, got {:?}", s.pending)
    };
    assert_eq!(cards.len(), 2);
    let feast = exiled(&s, &OracleId::new("test-feast"));
    let s = cast_from(&s, P0, feast, vec![], free()).unwrap();
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let one = settle(&option(&s, P0, 0));
    assert_eq!((one.player(P0).life, one.player(P1).life), (23, 20));
    let both = settle(&cast_from(&s, P0, bolt, vec![Target::Player(P1)], free()).unwrap());
    assert_eq!((both.player(P0).life, both.player(P1).life), (23, 17));
}

/// Kindred Charge: a hasty copy of each creature you control of the chosen
/// type, exiled at the next end step; the creatures copied stay.
#[test]
fn kindred_charge_copies_the_chosen_type() {
    let s = Scenario::new()
        .hand(P0, &[KINDRED_CHARGE])
        .mana(P0, ManaType::Red, 6)
        .permanent(P0, creature("Ox", &["Ox"], 2, 2))
        .permanent(P0, creature("Yak", &["Ox"], 3, 3))
        .permanent(P0, creature("Elk", &["Elk"], 1, 1))
        .permanent(P1, creature("Bull", &["Ox"], 1, 1))
        .unknown_library(P1, 3)
        .build();
    let s = name(&play(&s, P0, &KINDRED_CHARGE, vec![]), P0, "Ox");
    let tokens = |s: &GameState| -> Vec<(String, ObjectId)> {
        s.permanents()
            .filter(|o| o.card.is_token)
            .map(|o| (o.card.name.clone(), o.id))
            .collect()
    };
    let made = tokens(&s);
    let mut names: Vec<&str> = made.iter().map(|(n, _)| n.as_str()).collect();
    names.sort_unstable();
    assert_eq!(names, ["Ox", "Yak"]);
    let attackers: Vec<ObjectId> = made.iter().map(|(_, id)| *id).collect();
    let s = attack(&at_declare_attackers(&s), P0, &attackers, P1);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.player(P1).life, 15);
    let s = settle(&s);
    assert!(tokens(&s).is_empty());
    assert_eq!(s.permanents_controlled_by(P0).len(), 3);
}

/// `host` with Shifting Shadow, at P0's upkeep with its trigger on the
/// stack; P0's library is `library`, top first.
fn shadowed(host: CardDefinition, library: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[SHIFTING_SHADOW])
        .mana(P0, ManaType::Red, 3)
        .permanent(P0, host)
        .library(P0, library)
        .unknown_library(P1, 5)
        .build();
    let host = s.permanents_controlled_by(P0)[0];
    let s = play(&s, P0, &SHIFTING_SHADOW, vec![Target::Object(host)]);
    assert!(s.has_keyword(host, Keyword::Haste));
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    assert_eq!(s.stack.len(), 1);
    s
}

/// Shifting Shadow: the creature is destroyed, the first creature card
/// revealed replaces it with the Aura on it, and the rest go to the bottom.
#[test]
fn shifting_shadow_shifts() {
    let s = shadowed(
        creature("Ox", &["Ox"], 1, 1),
        &[FOREST, MOUNTAIN, GRIZZLY_BEARS, SHIVAN_DRAGON],
    );
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield_named(P0, "Ox").is_none());
    let (bears, shadow) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &SHIFTING_SHADOW));
    assert_eq!(s.object(shadow).unwrap().attached_to, Some(bears));
    let library: Vec<&str> = s
        .player(P0)
        .library
        .iter()
        .map(|id| s.object(*id).unwrap().card.name.as_str())
        .collect();
    assert_eq!(library.len(), 3);
    assert_eq!(library[0], "Shivan Dragon");
    // The next upkeep, the Bears' turn to go.
    let s = Scenario::new().unknown_library(P1, 5).add_to(&s);
    let s = advance_until(&s, |s| s.turn.number == 5 && s.turn.step == Step::Upkeep);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Rulings: an indestructible creature stays and the Aura still moves; with
/// no creature card, the Aura goes to the graveyard.
#[test]
fn shifting_shadow_with_an_indestructible_creature_or_no_creature_card() {
    let ox = || creature("Ox", &["Ox"], 1, 1);
    let sturdy = ox().with_keywords(&[Keyword::Indestructible]);
    let s = resolve_top(&shadowed(sturdy, &[FOREST, GRIZZLY_BEARS]));
    assert!(s.find_on_battlefield_named(P0, "Ox").is_some());
    let shadow = bf(&s, P0, &SHIFTING_SHADOW);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(s.object(shadow).unwrap().attached_to, Some(bears));

    let s = resolve_top(&shadowed(ox(), &[FOREST, MOUNTAIN]));
    assert_eq!(s.permanents_controlled_by(P0).len(), 0);
    assert!(s.find_in_graveyard(P0, &SHIFTING_SHADOW).is_some());
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Ruling: with the Aura gone before the ability resolves, the creature is
/// still destroyed and replaced, and nothing is attached.
#[test]
fn shifting_shadow_removed_in_response() {
    let s = shadowed(creature("Ox", &["Ox"], 1, 1), &[FOREST, GRIZZLY_BEARS]);
    let gone = CardDefinition::instant(OracleId::new("test-gone"), "Gone", "{0}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(
            ObjectFilter::permanent().with_type(CardType::Enchantment),
        )),
    );
    let s = Scenario::new().card_in_hand(P0, gone).add_to(&s);
    let id = s.find_in_hand_named(P0, "Gone").unwrap();
    let s = resolve_top(&cast_from(&s, P0, id, vec![], Payment::default()).unwrap());
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield_named(P0, "Ox").is_none());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &SHIFTING_SHADOW).is_some());
}

/// P0's declare attackers decision in this turn.
fn attackers_in(s: &GameState, turn: u32) -> GameState {
    advance_until(s, |s| {
        s.turn.number == turn && s.pending == Some(Decision::DeclareAttackers { player: P0 })
    })
}

/// Territorial Hellkite: it attacks your opponent if able, then sits the
/// next combat out tapped, and can choose them again after that.
#[test]
fn territorial_hellkite_attacks_every_other_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[TERRITORIAL_HELLKITE])
        .permanent(P1, test_jace())
        .life(P1, 40)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let hellkite = bf(&s, P0, &TERRITORIAL_HELLKITE);
    let first = attackers_in(&s, 1);
    assert!(
        try_declare_attack(&first, P0, &[], P1).is_err(),
        "it attacks if able"
    );
    let jace = AttackTarget::Planeswalker(named(&s, P1, "Test Jace"));
    let at_jace = GameAction::declare_attackers(
        P0,
        vec![AttackDeclaration {
            attacker: hellkite,
            target: jace,
        }],
    )
    .build();
    assert!(
        apply(&first, at_jace, &ApplyFlags::NONE).is_err(),
        "the player, not a planeswalker"
    );
    let s = attack(&first, P0, &[hellkite], P1);
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::BeginningOfCombat && s.stack.is_empty()
    });
    assert!(s.object(hellkite).unwrap().tapped);
    let s = attackers_in(&s, 5);
    assert!(!s.object(hellkite).unwrap().tapped, "it didn't attack");
    assert!(try_declare_attack(&s, P0, &[], P1).is_err());
}

/// Disrupt Decorum: the opponent's creatures there now attack each combat
/// if able, you being the only player to attack, until your next turn.
#[test]
fn disrupt_decorum_goads_their_creatures() {
    let s = Scenario::new()
        .hand(P0, &[DISRUPT_DECORUM])
        .mana(P0, ManaType::Red, 4)
        .permanent(P0, creature("Ox", &["Ox"], 1, 1))
        .permanent(P1, creature("Elk", &["Elk"], 1, 1))
        .permanent(P1, creature("Yak", &["Ox"], 1, 1))
        .card_in_hand(
            P1,
            creature("Hart", &["Elk"], 1, 1).with_keywords(&[Keyword::Haste]),
        )
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let s = play(&s, P0, &DISRUPT_DECORUM, vec![]);
    let (ox, elk, yak) = (
        named(&s, P0, "Ox"),
        named(&s, P1, "Elk"),
        named(&s, P1, "Yak"),
    );
    let goaded = |s: &GameState, id| s.goaders(id) == [P0];
    assert!(!goaded(&s, ox) && goaded(&s, elk) && goaded(&s, yak));
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain && s.priority == Some(P1)
    });
    let hart = s.find_in_hand_named(P1, "Hart").unwrap();
    let s = resolve_top(&cast_from(&s, P1, hart, vec![], Payment::default()).unwrap());
    assert!(!goaded(&s, named(&s, P1, "Hart")), "it came later");
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P1, &[elk], P0).is_err());
    let s = try_declare_attack(&s, P1, &[elk, yak], P0).unwrap();
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    assert!(!goaded(&s, elk) && !goaded(&s, yak));
}
