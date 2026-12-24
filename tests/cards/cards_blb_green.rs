//! Behaviour tests for the green Bloomburrow (BLB) cards, each checked
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn food() -> CardDefinition {
    cards::token(&cards::token_ids::FOOD).unwrap()
}

/// Thornvault Forager: "{T}, Forage: Add two mana in any combination of
/// colors." A mana ability paid by sacrificing a Food (no stack).
#[test]
fn thornvault_forager_forages_for_two_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[THORNVAULT_FORAGER])
        .permanent(P0, food())
        .build();
    let forager = s.find_on_battlefield(P0, &THORNVAULT_FORAGER).unwrap();
    let food = s.find_on_battlefield_named(P0, "Food Token").unwrap();
    let pay = Payment {
        additional: vec![
            AdditionalCost::Sacrifice(food),
            AdditionalCost::ManaCombination {
                source: forager,
                ability: 1,
                mana: vec![ManaType::Red, ManaType::Blue],
            },
        ],
        ..Payment::default()
    };
    let s = activate(&s, P0, forager, 1, vec![], pay).unwrap();
    assert!(s.stack.is_empty(), "a mana ability");
    assert!(s.find_on_battlefield_named(P0, "Food Token").is_none());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert!(s.object(forager).unwrap().tapped);
}

/// Thornvault Forager: "{3}{G}, {T}: Search your library for a Squirrel
/// card, reveal it, put it into your hand, then shuffle."
#[test]
fn thornvault_forager_finds_a_squirrel() {
    let s = Scenario::new()
        .battlefield(P0, &[THORNVAULT_FORAGER])
        .library(P0, &[FOREST, TREETOP_SENTRIES, FOREST])
        .mana(P0, ManaType::Green, 4)
        .build();
    let forager = s.find_on_battlefield(P0, &THORNVAULT_FORAGER).unwrap();
    let s = resolve_top(&activate(&s, P0, forager, 2, vec![], Payment::from_pool()).unwrap());
    let sentries = find_in_library(&s, P0, &TREETOP_SENTRIES).unwrap();
    let s = choose(&s, P0, vec![sentries]);
    assert!(s.find_in_hand(P0, &TREETOP_SENTRIES).is_some());
}

/// Treetop Sentries: "When this creature enters, you may forage. If you do,
/// draw a card."
#[test]
fn treetop_sentries_forages_to_draw() {
    let s = Scenario::new()
        .hand(P0, &[TREETOP_SENTRIES])
        .permanent(P0, food())
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Green, 4)
        .build();
    let food = s.find_on_battlefield_named(P0, "Food Token").unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &TREETOP_SENTRIES,
        vec![],
        Payment::from_pool(),
    )));
    let hand = s.player(P0).hand.len();
    // Only the Food can pay it (an empty graveyard).
    let drew = choose(&option(&s, P0, 0), P0, vec![food]);
    assert_eq!(drew.player(P0).hand.len(), hand + 1);
    let declined = option(&s, P0, 1);
    assert_eq!(declined.player(P0).hand.len(), hand);
    assert!(
        declined
            .find_on_battlefield_named(P0, "Food Token")
            .is_some()
    );
}

/// Bushy Bodyguard: "Offspring {2}. When this creature enters, you may
/// forage. If you do, put two +1/+1 counters on it."
#[test]
fn bushy_bodyguard_forages_for_counters() {
    let s = Scenario::new()
        .hand(P0, &[BUSHY_BODYGUARD])
        .graveyard(P0, &[FOREST, ISLAND, SWAMP])
        .mana(P0, ManaType::Green, 2)
        .build();
    let cards = s.player(P0).graveyard.clone();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &BUSHY_BODYGUARD,
        vec![],
        Payment::from_pool(),
    )));
    let exile = Payment {
        additional: cards.iter().map(|id| AdditionalCost::Exile(*id)).collect(),
        ..Payment::default()
    };
    let s = pay(&option(&s, P0, 0), P0, Some(exile));
    let bodyguard = s.find_on_battlefield(P0, &BUSHY_BODYGUARD).unwrap();
    assert_eq!(s.power(bodyguard), Some(4));
    assert_eq!(s.toughness(bodyguard), Some(3));
}

/// Bushy Bodyguard with offspring paid: a 1/1 token copy enters too.
#[test]
fn bushy_bodyguard_offspring_makes_a_token_copy() {
    let s = Scenario::new()
        .hand(P0, &[BUSHY_BODYGUARD])
        .mana(P0, ManaType::Green, 4)
        .build();
    let mut paid = Payment::from_pool();
    paid.additional.push(AdditionalCost::Offspring(0));
    let mut g = resolve_top(&cast(&s, P0, &BUSHY_BODYGUARD, vec![], paid));
    // Nothing to forage with: only the offspring trigger is left to do.
    while !g.stack.is_empty() {
        g = resolve_top(&g);
    }
    let all = g.find_all_on_battlefield(P0, &BUSHY_BODYGUARD);
    assert_eq!(all.len(), 2);
    let token = all
        .into_iter()
        .find(|id| g.object(*id).unwrap().card.is_token)
        .unwrap();
    assert_eq!(g.power(token), Some(1));
}

/// Three Tree Scribe: "Whenever this creature or another creature you
/// control leaves the battlefield without dying, put a +1/+1 counter on
/// target creature you control." Its own bounce triggers it (looking back,
/// 603.10a); a creature dying doesn't.
#[test]
fn three_tree_scribe_counts_itself_and_not_dying() {
    let s = Scenario::new()
        .battlefield(P0, &[THREE_TREE_SCRIBE, BEAR_CUB])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 2)
        .hand(P0, &[UNSUMMON, MURDER])
        .build();
    let scribe = s.find_on_battlefield(P0, &THREE_TREE_SCRIBE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();

    let s1 = resolve_top(&cast(
        &s,
        P0,
        &UNSUMMON,
        vec![Target::Object(scribe)],
        Payment::from_pool(),
    ));
    assert!(s1.find_in_hand(P0, &THREE_TREE_SCRIBE).is_some());
    let s1 = choose_targets(&s1, P0, vec![Target::Object(bear)]);
    let s1 = resolve_top(&s1);
    assert_eq!(s1.power(bear), Some(3), "its own departure counts");

    let s2 = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s2.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s2.stack.is_empty() && s2.pending.is_none(), "dying doesn't");
}

/// Innkeeper's Talent: "At the beginning of combat on your turn, put a
/// +1/+1 counter on target creature you control." Level 3: "If you would
/// put one or more counters on a permanent or player, put twice that many
/// of each of those kinds of counters on that permanent or player
/// instead."
#[test]
fn innkeepers_talent_counters_and_doubling() {
    for (level, counters) in [(None, 1), (Some(3), 2)] {
        let mut sc = Scenario::new().battlefield(P0, &[INNKEEPERS_TALENT, BEAR_CUB]);
        if let Some(level) = level {
            sc = sc.class_level(P0, &INNKEEPERS_TALENT, level);
        }
        let s = sc.build();
        let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::TriggerTargets { .. }))
        });
        assert_eq!(s.turn.step, Step::BeginningOfCombat);
        let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
        assert_eq!(
            s.object(bear)
                .unwrap()
                .counter(&CounterKind::PlusOnePlusOne),
            counters
        );
    }
}

/// Innkeeper's Talent level 3 doubles the poison counters a creature with
/// infect you control gives a player (rules 120.3b, 122.6).
#[test]
fn innkeepers_talent_doubles_poison_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[INNKEEPERS_TALENT, GLISTENER_ELF])
        .class_level(P0, &INNKEEPERS_TALENT, 3)
        .build();
    let elf = s.find_on_battlefield(P0, &GLISTENER_ELF).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(elf)]));
    // Glistener Elf is 3/3 with two +1/+1 counters: 3 damage, 6 poison.
    let s = hit_unblocked(&s, elf);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).poison(), 6);
}

/// Innkeeper's Talent level 2: "Permanents you control with counters on
/// them have ward {1}." Only the creature with a counter gets it.
#[test]
fn innkeepers_talent_gives_ward_to_permanents_with_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[INNKEEPERS_TALENT, BEAR_CUB, GRIZZLY_BEARS])
        .class_level(P0, &INNKEEPERS_TALENT, 2)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let before = s.abilities_of(cub).len();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert_eq!(s.abilities_of(cub).len(), before + 1, "ward {{1}}");
    assert_eq!(s.abilities_of(bears).len(), before, "no counter, no ward");
}

// ---------------------------------------------------------------------------

/// A vanilla instant that costs `cost`, to spend mana on spells.
fn test_spell(name: &str, cost: &str) -> CardDefinition {
    CardDefinition::instant(OracleId::new(name), name, cost).spell(vec![], Effect::Sequence(vec![]))
}

/// A vanilla creature card with these subtypes.
fn test_creature(name: &str, subtypes: &[&str], power: i32, toughness: i32) -> CardDefinition {
    CardDefinition::creature(OracleId::new(name), name, "{0}", subtypes, power, toughness)
}

/// A vanilla green creature token.
fn token_card(name: &str, subtype: &str, power: i32, toughness: i32) -> CardDefinition {
    CardDefinition::creature_token(name, &[Color::Green], &[subtype], power, toughness)
}

fn cast_named(s: &GameState, player: PlayerId, name: &str) -> GameState {
    let card = s.find_in_hand_named(player, name).unwrap();
    cast_from(s, player, card, vec![], Payment::from_pool()).unwrap()
}

fn named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents_controlled_by(p)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == name)
        .count()
}

/// Resolves everything on the stack (no decisions expected).
fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    s
}

/// The candidates of a pending "choose objects" decision.
fn offered_cards(s: &GameState) -> Vec<ObjectId> {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseObjects { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a choose-objects decision, got {other:?}"),
    }
}

/// Bakersbane Duo: "When this creature enters, create a Food token."
#[test]
fn bakersbane_duo_makes_a_food() {
    let s = Scenario::new()
        .hand(P0, &[BAKERSBANE_DUO])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_all(&cast(&s, P0, &BAKERSBANE_DUO, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &BAKERSBANE_DUO).is_some());
    assert_eq!(named(&s, P0, "Food Token"), 1);
}

/// Bakersbane Duo: "Whenever you expend 4, this creature gets +1/+1 until
/// end of turn." Three mana spent isn't enough; the fourth triggers it.
#[test]
fn bakersbane_duo_grows_when_you_expend_4() {
    let s = Scenario::new()
        .battlefield(P0, &[BAKERSBANE_DUO])
        .card_in_hand(P0, test_spell("Three", "{3}"))
        .card_in_hand(P0, test_spell("One", "{1}"))
        .mana(P0, ManaType::Green, 4)
        .build();
    let duo = s.find_on_battlefield(P0, &BAKERSBANE_DUO).unwrap();
    let s = cast_named(&s, P0, "Three");
    assert_eq!(s.stack.len(), 1, "only 3 mana spent so far");
    let s = resolve_all(&s);
    let s = cast_named(&s, P0, "One");
    assert_eq!(s.stack.len(), 2, "the fourth mana: expend 4");
    let s = resolve_top(&s);
    assert_eq!(s.power(duo), Some(3));
    assert_eq!(s.toughness(duo), Some(3));
}

/// Bark-Knuckle Boxer: "Whenever you expend 4, this creature gains
/// indestructible until end of turn."
#[test]
fn bark_knuckle_boxer_gains_indestructible_when_you_expend_4() {
    let s = Scenario::new()
        .battlefield(P0, &[BARK_KNUCKLE_BOXER])
        .card_in_hand(P0, test_spell("Three", "{3}"))
        .card_in_hand(P0, test_spell("Four", "{4}"))
        .mana(P0, ManaType::Green, 4)
        .build();
    let boxer = s.find_on_battlefield(P0, &BARK_KNUCKLE_BOXER).unwrap();
    let three = resolve_all(&cast_named(&s, P0, "Three"));
    assert!(!three.has_keyword(boxer, Keyword::Indestructible));
    let four = resolve_top(&cast_named(&s, P0, "Four"));
    assert!(four.has_keyword(boxer, Keyword::Indestructible));
}

/// Brambleguard Veteran: "Whenever you expend 4, Raccoons you control get
/// +1/+1 and gain vigilance until end of turn." Only Raccoons.
#[test]
fn brambleguard_veteran_pumps_raccoons_when_you_expend_4() {
    let s = Scenario::new()
        .battlefield(P0, &[BRAMBLEGUARD_VETERAN, BEAR_CUB])
        .permanent(P0, test_creature("Raccoon Pal", &["Raccoon"], 1, 1))
        .card_in_hand(P0, test_spell("Four", "{4}"))
        .mana(P0, ManaType::Green, 4)
        .build();
    let veteran = s.find_on_battlefield(P0, &BRAMBLEGUARD_VETERAN).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let pal = s.find_on_battlefield_named(P0, "Raccoon Pal").unwrap();
    let s = resolve_top(&cast_named(&s, P0, "Four"));
    assert_eq!(s.power(veteran), Some(4));
    assert_eq!(s.power(pal), Some(2));
    assert!(s.has_keyword(pal, Keyword::Vigilance));
    assert_eq!(s.power(cub), Some(2), "not a Raccoon");
    assert!(!s.has_keyword(cub, Keyword::Vigilance));
}

/// Cache Grab: "Mill four cards. You may put a permanent card from among
/// the cards milled this way into your hand. If you control a Squirrel or
/// returned a Squirrel card to your hand this way, create a Food token."
/// Returning a Squirrel card makes a Food; an instant can't be chosen.
#[test]
fn cache_grab_returning_a_squirrel_makes_a_food() {
    let s = Scenario::new()
        .hand(P0, &[CACHE_GRAB])
        .library(
            P0,
            &[THORNVAULT_FORAGER, BEAR_CUB, UNSUMMON, FOREST, ISLAND],
        )
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &CACHE_GRAB, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).graveyard.len(), 4, "four milled");
    let unsummon = s.find_in_graveyard(P0, &UNSUMMON).unwrap();
    let candidates = offered_cards(&s);
    assert_eq!(candidates.len(), 3, "the permanent cards milled");
    assert!(!candidates.contains(&unsummon));
    let forager = s.find_in_graveyard(P0, &THORNVAULT_FORAGER).unwrap();
    let s = choose(&s, P0, vec![forager]);
    assert!(s.find_in_hand(P0, &THORNVAULT_FORAGER).is_some());
    assert_eq!(named(&s, P0, "Food Token"), 1);
}

/// Cache Grab: a Squirrel that was only milled, not returned, doesn't make
/// a Food; neither does returning another permanent card.
#[test]
fn cache_grab_without_a_squirrel_makes_no_food() {
    let s = Scenario::new()
        .hand(P0, &[CACHE_GRAB])
        .library(
            P0,
            &[THORNVAULT_FORAGER, BEAR_CUB, UNSUMMON, FOREST, ISLAND],
        )
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &CACHE_GRAB, vec![], Payment::from_pool()));
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let taken = choose(&s, P0, vec![cub]);
    assert!(taken.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!(named(&taken, P0, "Food Token"), 0);
    let none = choose(&s, P0, vec![]);
    assert_eq!(none.player(P0).hand.len(), 0);
    assert_eq!(named(&none, P0, "Food Token"), 0);
}

/// Cache Grab: controlling a Squirrel is enough, even taking no card.
#[test]
fn cache_grab_with_a_squirrel_in_play_makes_a_food() {
    let s = Scenario::new()
        .hand(P0, &[CACHE_GRAB])
        .battlefield(P0, &[THORNVAULT_FORAGER])
        .library(P0, &[BEAR_CUB, FOREST, ISLAND, GRIZZLY_BEARS, SWAMP])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &CACHE_GRAB, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![]);
    assert_eq!(named(&s, P0, "Food Token"), 1);
}

/// Clifftop Lookout: "Reach. When this creature enters, reveal cards from
/// the top of your library until you reveal a land card. Put that card onto
/// the battlefield tapped and the rest on the bottom of your library in a
/// random order."
#[test]
fn clifftop_lookout_puts_the_first_land_onto_the_battlefield_tapped() {
    let s = Scenario::new()
        .hand(P0, &[CLIFFTOP_LOOKOUT])
        .library(P0, &[BEAR_CUB, GRIZZLY_BEARS, FOREST, ISLAND])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &CLIFFTOP_LOOKOUT,
        vec![],
        Payment::from_pool(),
    ));
    let lookout = s.find_on_battlefield(P0, &CLIFFTOP_LOOKOUT).unwrap();
    assert!(s.has_keyword(lookout, Keyword::Reach));
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(s.object(forest).unwrap().tapped);
    assert_eq!(s.player(P0).library.len(), 3);
    assert!(
        s.find_on_battlefield(P0, &ISLAND).is_none(),
        "the Island was never revealed"
    );
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Island", "still on top");
}

/// Curious Forager: "When this creature enters, you may forage. When you
/// do, return target permanent card from your graveyard to your hand."
#[test]
fn curious_forager_forages_to_return_a_permanent_card() {
    let s = Scenario::new()
        .hand(P0, &[CURIOUS_FORAGER])
        .permanent(P0, food())
        .graveyard(P0, &[BEAR_CUB, UNSUMMON])
        .mana(P0, ManaType::Green, 3)
        .build();
    let food = s.find_on_battlefield_named(P0, "Food Token").unwrap();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let unsummon = s.find_in_graveyard(P0, &UNSUMMON).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &CURIOUS_FORAGER,
        vec![],
        Payment::from_pool(),
    )));
    // The Food is the only way to pay (two cards in the graveyard).
    let s = choose(&option(&s, P0, 0), P0, vec![food]);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let refused = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(unsummon)],
        },
        &ApplyFlags::NONE,
    );
    assert!(refused.is_err(), "an instant isn't a permanent card");
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!(named(&s, P0, "Food Token"), 0);
}

/// Curious Forager: declining to forage returns nothing.
#[test]
fn curious_forager_does_nothing_if_you_dont_forage() {
    let s = Scenario::new()
        .hand(P0, &[CURIOUS_FORAGER])
        .permanent(P0, food())
        .graveyard(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &CURIOUS_FORAGER,
        vec![],
        Payment::from_pool(),
    )));
    let s = option(&s, P0, 1);
    assert!(s.pending.is_none() && s.stack.is_empty());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(named(&s, P0, "Food Token"), 1);
}

/// Druid of the Spade: "As long as you control a token, this creature gets
/// +2/+0 and has trample." An opponent's token doesn't count.
#[test]
fn druid_of_the_spade_needs_a_token_of_yours() {
    let plain = Scenario::new()
        .battlefield(P0, &[DRUID_OF_THE_SPADE])
        .permanent(P1, token_card("Squirrel", "Squirrel", 1, 1))
        .build();
    let druid = plain.find_on_battlefield(P0, &DRUID_OF_THE_SPADE).unwrap();
    assert_eq!(plain.power(druid), Some(2));
    assert!(!plain.has_keyword(druid, Keyword::Trample));
    let s = Scenario::new()
        .battlefield(P0, &[DRUID_OF_THE_SPADE])
        .permanent(P0, token_card("Squirrel", "Squirrel", 1, 1))
        .build();
    let druid = s.find_on_battlefield(P0, &DRUID_OF_THE_SPADE).unwrap();
    assert_eq!(s.power(druid), Some(4));
    assert_eq!(s.toughness(druid), Some(3));
    assert!(s.has_keyword(druid, Keyword::Trample));
}

/// Fecund Greenshell: "Reach. As long as you control ten or more lands,
/// creatures you control get +2/+2."
#[test]
fn fecund_greenshell_pumps_the_team_with_ten_lands() {
    let nine = Scenario::new()
        .battlefield(P0, &[FECUND_GREENSHELL, BEAR_CUB])
        .battlefield(P0, &[FOREST; 9])
        .build();
    let shell = nine.find_on_battlefield(P0, &FECUND_GREENSHELL).unwrap();
    assert!(nine.has_keyword(shell, Keyword::Reach));
    assert_eq!(nine.power(shell), Some(4));
    let ten = Scenario::new()
        .battlefield(P0, &[FECUND_GREENSHELL, BEAR_CUB])
        .battlefield(P0, &[FOREST; 10])
        .build();
    let shell = ten.find_on_battlefield(P0, &FECUND_GREENSHELL).unwrap();
    let cub = ten.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(ten.power(shell), Some(6));
    assert_eq!(ten.toughness(shell), Some(8));
    assert_eq!(ten.power(cub), Some(4));
}

/// Fecund Greenshell: "Whenever this creature or another creature you
/// control with toughness greater than its power enters, look at the top
/// card of your library. If it's a land card, you may put it onto the
/// battlefield tapped. Otherwise, put it into your hand."
#[test]
fn fecund_greenshell_digs_for_lands_when_a_defender_enters() {
    let wall = || test_creature("Wall of Reeds", &["Wall"], 0, 4);
    // A land on top: put it onto the battlefield tapped, or (the card's
    // ruling) into your hand.
    let s = Scenario::new()
        .battlefield(P0, &[FECUND_GREENSHELL])
        .card_in_hand(P0, wall())
        .library(P0, &[FOREST, BEAR_CUB])
        .build();
    let s = cast_named(&s, P0, "Wall of Reeds");
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let yes = option(&s, P0, 1);
    let forest = yes.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(yes.object(forest).unwrap().tapped);
    let no = option(&s, P0, 0);
    assert!(no.find_on_battlefield(P0, &FOREST).is_none());
    assert!(no.find_in_hand(P0, &FOREST).is_some(), "into the hand");
    assert_eq!(no.player(P0).library.len(), 1);
    // A nonland on top goes to the hand.
    let s = Scenario::new()
        .battlefield(P0, &[FECUND_GREENSHELL])
        .card_in_hand(P0, wall())
        .library(P0, &[BEAR_CUB, FOREST])
        .build();
    let s = resolve_all(&cast_named(&s, P0, "Wall of Reeds"));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    // A creature that is no bigger in toughness doesn't trigger.
    let s = Scenario::new()
        .battlefield(P0, &[FECUND_GREENSHELL])
        .card_in_hand(P0, test_creature("Plain Bear", &["Bear"], 2, 2))
        .library(P0, &[BEAR_CUB, FOREST])
        .build();
    let s = resolve_all(&cast_named(&s, P0, "Plain Bear"));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_none());
}

/// Fecund Greenshell triggers for itself too (toughness 6, power 4).
#[test]
fn fecund_greenshell_triggers_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[FECUND_GREENSHELL])
        .library(P0, &[BEAR_CUB, FOREST])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &FECUND_GREENSHELL,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
}

/// For the Common Good: "Create X tokens that are copies of target token
/// you control. Then tokens you control gain indestructible until your next
/// turn. You gain 1 life for each token you control."
#[test]
fn for_the_common_good_copies_a_token() {
    let s = Scenario::new()
        .hand(P0, &[FOR_THE_COMMON_GOOD])
        .battlefield(P0, &[BEAR_CUB])
        .permanent(P0, token_card("Squirrel", "Squirrel", 1, 1))
        .permanent(P1, token_card("Opposing Frog", "Frog", 1, 1))
        .mana(P0, ManaType::Green, 5)
        .build();
    let mine = s.find_on_battlefield_named(P0, "Squirrel Token").unwrap();
    let theirs = s.find_on_battlefield_named(P1, "Opposing Frog").unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    for bad in [theirs, cub] {
        assert!(
            try_cast(
                &s,
                P0,
                &FOR_THE_COMMON_GOOD,
                vec![Target::Object(bad)],
                Payment::from_pool()
            )
            .is_err(),
            "only a token you control"
        );
    }
    let life = s.player(P0).life;
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &FOR_THE_COMMON_GOOD,
        vec![Target::Object(mine)],
        2,
        Payment::from_pool(),
    ));
    let squirrels: Vec<ObjectId> = s
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == "Squirrel Token")
        .collect();
    assert_eq!(squirrels.len(), 3);
    for t in &squirrels {
        assert!(s.has_keyword(*t, Keyword::Indestructible));
    }
    assert!(!s.has_keyword(cub, Keyword::Indestructible), "not a token");
    assert!(!s.has_keyword(theirs, Keyword::Indestructible));
    assert_eq!(s.player(P0).life, life + 3, "one life per token");
}

/// Galewind Moose: "Flash. Reach, vigilance, trample."
#[test]
fn galewind_moose_has_flash_and_its_keywords() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .hand(P0, &[GALEWIND_MOOSE])
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = resolve_top(&cast(&s, P0, &GALEWIND_MOOSE, vec![], Payment::from_pool()));
    let moose = s.find_on_battlefield(P0, &GALEWIND_MOOSE).unwrap();
    for k in [Keyword::Reach, Keyword::Vigilance, Keyword::Trample] {
        assert!(s.has_keyword(moose, k));
    }
    assert_eq!(s.power(moose), Some(6));
}

/// Hazardroot Herbalist: "Whenever you attack, target creature you control
/// gets +1/+0 until end of turn. If that creature is a token, it also gains
/// deathtouch until end of turn."
#[test]
fn hazardroot_herbalist_pumps_and_gives_a_token_deathtouch() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HAZARDROOT_HERBALIST, BEAR_CUB])
        .permanent(P0, token_card("Squirrel", "Squirrel", 1, 1))
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let squirrel = s.find_on_battlefield_named(P0, "Squirrel Token").unwrap();
    let attacked = attack(&s, P0, &[cub], P1);
    let nontoken = resolve_top(&choose_targets(&attacked, P0, vec![Target::Object(cub)]));
    assert_eq!(nontoken.power(cub), Some(3));
    assert!(!nontoken.has_keyword(cub, Keyword::Deathtouch));
    let token = resolve_top(&choose_targets(
        &attacked,
        P0,
        vec![Target::Object(squirrel)],
    ));
    assert_eq!(token.power(squirrel), Some(2));
    assert!(token.has_keyword(squirrel, Keyword::Deathtouch));
}

/// Heaped Harvest: "When this artifact enters and when you sacrifice it,
/// you may search your library for a basic land card, put it onto the
/// battlefield tapped, then shuffle. {2}, {T}, Sacrifice this artifact: You
/// gain 3 life."
#[test]
fn heaped_harvest_fetches_a_land_entering_and_when_sacrificed() {
    let s = Scenario::new()
        .hand(P0, &[HEAPED_HARVEST])
        .library(P0, &[FOREST, ISLAND, BEAR_CUB])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &HEAPED_HARVEST, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    // "You may search": decline, or search.
    let declined = option(&s, P0, 0);
    assert!(declined.find_on_battlefield(P0, &FOREST).is_none());
    let s = option(&s, P0, 1);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(s.object(forest).unwrap().tapped);
    // Sacrificing it (the Food ability) searches again.
    let harvest = s.find_on_battlefield(P0, &HEAPED_HARVEST).unwrap();
    let mana = Payment::from_pool();
    let mut s = s;
    s.player_mut(P0).mana_pool.add(ManaType::Green, 2);
    let index = ability_index(&s, harvest, "gain 3 life");
    let life = s.player(P0).life;
    let s = activate(&s, P0, harvest, index, vec![], mana).unwrap();
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    assert!(s.find_on_battlefield(P0, &ISLAND).is_some());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, life + 3);
}

/// High Stride: "Target creature gets +1/+3 and gains reach until end of
/// turn. Untap it."
#[test]
fn high_stride_pumps_gives_reach_and_untaps() {
    let s = Scenario::new()
        .hand(P0, &[HIGH_STRIDE])
        .battlefield_tapped(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 1)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HIGH_STRIDE,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(cub), Some(3));
    assert_eq!(s.toughness(cub), Some(5));
    assert!(s.has_keyword(cub, Keyword::Reach));
    assert!(!s.object(cub).unwrap().tapped);
}

/// Hivespine Wolverine: "When this creature enters, choose one — • Put a
/// +1/+1 counter on target creature you control. • This creature fights
/// target creature token. • Destroy target artifact or enchantment."
#[test]
fn hivespine_wolverine_modes() {
    let setup = || {
        Scenario::new()
            .hand(P0, &[HIVESPINE_WOLVERINE])
            .battlefield(P0, &[BEAR_CUB])
            .permanent(P1, token_card("Squirrel", "Squirrel", 1, 1))
            .permanent(P1, food())
            .battlefield(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Green, 5)
            .build()
    };
    let enter = |s: &GameState, mode: usize| {
        let s = resolve_top(&cast(
            s,
            P0,
            &HIVESPINE_WOLVERINE,
            vec![],
            Payment::from_pool(),
        ));
        assert!(matches!(s.pending, Some(Decision::TriggerMode { .. })));
        option(&s, P0, mode)
    };
    // Mode 1: a counter on a creature you control.
    let s = setup();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&choose_targets(
        &enter(&s, 0),
        P0,
        vec![Target::Object(cub)],
    ));
    assert_eq!(s.power(cub), Some(3));
    // Mode 2: fights a creature token only.
    let s = setup();
    let squirrel = s.find_on_battlefield_named(P1, "Squirrel Token").unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = enter(&s, 1);
    let refused = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(bears)],
        },
        &ApplyFlags::NONE,
    );
    assert!(refused.is_err(), "not a token");
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(squirrel)]));
    assert!(s.find_on_battlefield_named(P1, "Squirrel Token").is_none());
    let wolverine = s.find_on_battlefield(P0, &HIVESPINE_WOLVERINE).unwrap();
    assert_eq!(s.object(wolverine).unwrap().damage, 1);
    // Mode 3: destroy an artifact or enchantment.
    let s = setup();
    let food_id = s.find_on_battlefield_named(P1, "Food Token").unwrap();
    let s = resolve_top(&choose_targets(
        &enter(&s, 2),
        P0,
        vec![Target::Object(food_id)],
    ));
    assert!(s.find_on_battlefield_named(P1, "Food Token").is_none());
}

/// Honored Dreyleader: "Trample. When this creature enters, put a +1/+1
/// counter on it for each other Squirrel and/or Food you control. Whenever
/// another Squirrel or Food you control enters, put a +1/+1 counter on this
/// creature."
#[test]
fn honored_dreyleader_counts_squirrels_and_food_entering_and_after() {
    let s = Scenario::new()
        .hand(P0, &[HONORED_DREYLEADER])
        .battlefield(P0, &[THORNVAULT_FORAGER, BEAR_CUB])
        .permanent(P0, food())
        .permanent(P1, food())
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &HONORED_DREYLEADER,
        vec![],
        Payment::from_pool(),
    ));
    let leader = s.find_on_battlefield(P0, &HONORED_DREYLEADER).unwrap();
    assert!(s.has_keyword(leader, Keyword::Trample));
    assert_eq!(s.power(leader), Some(3), "a Squirrel and a Food");
}

/// Honored Dreyleader: another Squirrel or Food entering adds a counter; a
/// Bear or an opponent's Food doesn't.
#[test]
fn honored_dreyleader_grows_as_squirrels_and_foods_enter() {
    let s = Scenario::new()
        .battlefield(P0, &[HONORED_DREYLEADER])
        .card_in_hand(P0, test_creature("Acorn Thief", &["Squirrel"], 1, 1))
        .card_in_hand(P0, test_creature("Plain Bear", &["Bear"], 2, 2))
        .build();
    let leader = s.find_on_battlefield(P0, &HONORED_DREYLEADER).unwrap();
    let s = resolve_all(&cast_named(&s, P0, "Plain Bear"));
    assert_eq!(s.power(leader), Some(1));
    let s = resolve_all(&cast_named(&s, P0, "Acorn Thief"));
    assert_eq!(s.power(leader), Some(2));
}

/// A payment from the pool that also promises a gift to the opponent.
fn gift_payment() -> Payment {
    Payment {
        additional: vec![AdditionalCost::Gift(P1)],
        ..Payment::from_pool()
    }
}

/// Resolves the stack, choosing the first of `targets` for each trigger
/// that asks.
fn resolve_with_targets(s: &GameState, player: PlayerId, targets: Vec<Target>) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() || s.pending.is_some() {
        s = match &s.pending {
            Some(Decision::TriggerTargets { .. }) => choose_targets(&s, player, targets.clone()),
            _ => resolve_top(&s),
        };
    }
    s
}

/// Hunter's Talent: "When this Class enters, target creature you control
/// deals damage equal to its power to target creature you don't control."
#[test]
fn hunters_talent_bites_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[HUNTERS_TALENT])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .mana(P0, ManaType::Green, 2)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(&s, P0, &HUNTERS_TALENT, vec![], Payment::from_pool()));
    let refused = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(cub), Target::Object(cub)],
        },
        &ApplyFlags::NONE,
    );
    assert!(
        refused.is_err(),
        "the second target is a creature you don't control"
    );
    let s = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Object(cub), Target::Object(bears)],
    ));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(
        s.find_on_battlefield(P0, &BEAR_CUB).is_some(),
        "no damage back"
    );
}

/// Hunter's Talent, level 2: "Whenever you attack, target attacking creature
/// gets +1/+0 and gains trample until end of turn."
#[test]
fn hunters_talent_level_two_pumps_an_attacker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HUNTERS_TALENT, BEAR_CUB])
        .class_level(P0, &HUNTERS_TALENT, 2)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[cub], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert_eq!(s.power(cub), Some(3));
    assert!(s.has_keyword(cub, Keyword::Trample));
}

/// Hunter's Talent, level 3: "At the beginning of your end step, if you
/// control a creature with power 4 or greater, draw a card."
#[test]
fn hunters_talent_level_three_draws_with_a_big_creature() {
    for (creature, draws) in [(SERRA_ANGEL, 1), (BEAR_CUB, 0)] {
        let s = Scenario::new()
            .step(Step::PostcombatMain)
            .battlefield(P0, &[HUNTERS_TALENT, creature])
            .class_level(P0, &HUNTERS_TALENT, 3)
            .library(P0, &[FOREST, FOREST])
            .build();
        let s = advance_until(&s, |s| s.turn.step == Step::End);
        assert_eq!(s.stack.len(), draws);
        let s = resolve_all(&s);
        assert_eq!(s.player(P0).hand.len(), draws);
    }
}

/// Keen-Eyed Curator: "As long as there are four or more card types among
/// cards exiled with this creature, it gets +4/+4 and has trample. {1}:
/// Exile target card from a graveyard."
#[test]
fn keen_eyed_curator_grows_with_four_card_types() {
    let s = Scenario::new()
        .battlefield(P0, &[KEEN_EYED_CURATOR])
        .graveyard(P0, &[BEAR_CUB, GRIZZLY_BEARS, FOREST])
        .card_in_graveyard(
            P1,
            CardDefinition::artifact(OracleId::new("Test Trinket"), "Test Trinket", "{0}"),
        )
        .card_in_graveyard(P1, test_spell("Test Instant", "{0}"))
        .mana(P0, ManaType::Green, 5)
        .build();
    let curator = s.find_on_battlefield(P0, &KEEN_EYED_CURATOR).unwrap();
    let index = ability_index(&s, curator, "Exile target card");
    let exile = |s: &GameState, card: ObjectId| {
        resolve_top(
            &activate(
                s,
                P0,
                curator,
                index,
                vec![Target::Object(card)],
                Payment::from_pool(),
            )
            .unwrap(),
        )
    };
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let grizzly = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let trinket = s.find_in_graveyard_named(P1, "Test Trinket").unwrap();
    let instant = s.find_in_graveyard_named(P1, "Test Instant").unwrap();
    // Two creatures, a land, an artifact: three types.
    let mut s = s;
    for card in [bear, grizzly, forest, trinket] {
        s = exile(&s, card);
    }
    assert_eq!(s.exile.len(), 4);
    assert_eq!(s.power(curator), Some(3), "only three card types");
    assert!(!s.has_keyword(curator, Keyword::Trample));
    // An instant makes four.
    s = exile(&s, instant);
    assert_eq!(s.power(curator), Some(7));
    assert_eq!(s.toughness(curator), Some(7));
    assert!(s.has_keyword(curator, Keyword::Trample));
}

/// Longstalk Brawl: "Gift a tapped Fish. Choose target creature you control
/// and target creature you don't control. Put a +1/+1 counter on the
/// creature you control if the gift was promised. Then those creatures fight
/// each other."
#[test]
fn longstalk_brawl_counter_only_with_the_gift() {
    let s = Scenario::new()
        .hand(P0, &[LONGSTALK_BRAWL])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let targets = vec![Target::Object(cub), Target::Object(bears)];
    assert!(
        try_cast(
            &s,
            P0,
            &LONGSTALK_BRAWL,
            vec![Target::Object(cub), Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err(),
        "the second target is one you don't control"
    );
    let plain = resolve_top(&cast(
        &s,
        P0,
        &LONGSTALK_BRAWL,
        targets.clone(),
        Payment::from_pool(),
    ));
    assert!(
        plain.find_on_battlefield(P0, &BEAR_CUB).is_none(),
        "2 damage back"
    );
    assert!(plain.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(named(&plain, P1, "Fish Token"), 0);
    let gifted = resolve_top(&cast(&s, P0, &LONGSTALK_BRAWL, targets, gift_payment()));
    let cub = gifted.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(gifted.power(cub), Some(3));
    assert!(gifted.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let fish = gifted.find_on_battlefield_named(P1, "Fish Token").unwrap();
    assert!(gifted.object(fish).unwrap().tapped, "a tapped Fish");
}

/// Lumra, Bellow of the Woods: "Reach, vigilance. Lumra's power and toughness
/// are each equal to the number of lands you control. When Lumra enters, mill
/// four cards. Then return all land cards from your graveyard to the
/// battlefield tapped."
#[test]
fn lumra_mills_and_returns_every_land_from_your_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[LUMRA_BELLOW_OF_THE_WOODS])
        .battlefield(P0, &[FOREST; 2])
        .graveyard(P0, &[MOUNTAIN, BEAR_CUB])
        .graveyard(P1, &[SWAMP])
        .library(P0, &[ISLAND, BEAR_CUB, FOREST, GRIZZLY_BEARS, SWAMP])
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &LUMRA_BELLOW_OF_THE_WOODS,
        vec![],
        Payment::from_pool(),
    ));
    let lumra = s
        .find_on_battlefield(P0, &LUMRA_BELLOW_OF_THE_WOODS)
        .unwrap();
    for k in [Keyword::Reach, Keyword::Vigilance] {
        assert!(s.has_keyword(lumra, k));
    }
    // Two Forests, plus Mountain, Island and Forest returned (Swamp was
    // the fifth card; the opponent's Swamp stays).
    let lands = [FOREST, MOUNTAIN, ISLAND]
        .iter()
        .map(|l| s.find_all_on_battlefield(P0, l).len())
        .sum::<usize>();
    assert_eq!(lands, 5);
    assert!(s.find_in_graveyard(P1, &SWAMP).is_some());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &SWAMP).is_none());
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    assert!(s.object(island).unwrap().tapped);
    assert_eq!(s.power(lumra), Some(5));
    assert_eq!(s.toughness(lumra), Some(5));
}

/// Mistbreath Elder: "At the beginning of your upkeep, return another
/// creature you control to its owner's hand. If you do, put a +1/+1 counter
/// on this creature. Otherwise, you may return this creature to its owner's
/// hand."
#[test]
fn mistbreath_elder_returns_another_creature_for_a_counter() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[MISTBREATH_ELDER, BEAR_CUB])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let elder = s.find_on_battlefield(P0, &MISTBREATH_ELDER).unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let s = resolve_all(&s);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!(s.power(elder), Some(3));
}

/// Mistbreath Elder alone: it may return itself, or stay.
#[test]
fn mistbreath_elder_alone_may_return_itself() {
    let setup = || {
        Scenario::new()
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &[MISTBREATH_ELDER])
            .unknown_library(P0, 3)
            .unknown_library(P1, 3)
            .build()
    };
    let s = advance_until(&setup(), |s| {
        s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let stay = option(&s, P0, 0);
    let elder = stay.find_on_battlefield(P0, &MISTBREATH_ELDER).unwrap();
    assert_eq!(stay.power(elder), Some(2), "no counter without another");
    let back = option(&s, P0, 1);
    assert!(back.find_in_hand(P0, &MISTBREATH_ELDER).is_some());
}

/// Pawpatch Formation: "Choose one — • Destroy target creature with flying.
/// • Destroy target enchantment. • Draw a card. Create a Food token."
#[test]
fn pawpatch_formation_modes() {
    let setup = || {
        Scenario::new()
            .hand(P0, &[PAWPATCH_FORMATION])
            .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
            .permanent(
                P1,
                CardDefinition::enchantment(OracleId::new("Test Aura"), "Test Aura", "{0}"),
            )
            .library(P0, &[FOREST])
            .mana(P0, ManaType::Green, 2)
            .build()
    };
    let s = setup();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let aura = s.find_on_battlefield_named(P1, "Test Aura").unwrap();
    let flyer = |target| {
        try_cast_mode(
            &s,
            P0,
            &PAWPATCH_FORMATION,
            vec![Target::Object(target)],
            Some(0),
        )
    };
    assert!(flyer(cub).is_err(), "no flying");
    let killed = resolve_top(&flyer(angel).unwrap());
    assert!(killed.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    let ench = resolve_top(&cast_mode(
        &s,
        P0,
        &PAWPATCH_FORMATION,
        vec![Target::Object(aura)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(ench.find_on_battlefield_named(P1, "Test Aura").is_none());
    let food = resolve_top(&cast_mode(
        &s,
        P0,
        &PAWPATCH_FORMATION,
        vec![],
        Payment::from_pool(),
        Some(2),
    ));
    assert_eq!(food.player(P0).hand.len(), 1);
    assert_eq!(named(&food, P0, "Food Token"), 1);
}

fn try_cast_mode(
    s: &GameState,
    player: PlayerId,
    card: &OracleId,
    targets: Vec<Target>,
    mode: Option<usize>,
) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand(player, card).unwrap();
    apply(
        s,
        GameAction::cast(player, card)
            .targets(targets)
            .payment(Payment::from_pool())
            .mode(mode)
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Pawpatch Recruit: "Offspring {2}. Trample. Whenever a creature you control
/// becomes the target of a spell or ability an opponent controls, put a
/// +1/+1 counter on target creature you control other than that creature."
#[test]
fn pawpatch_recruit_counters_another_creature_when_one_is_targeted() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[PAWPATCH_RECRUIT, BEAR_CUB])
        .hand(P1, &[HIGH_STRIDE])
        .mana(P1, ManaType::Green, 1)
        .build();
    let recruit = s.find_on_battlefield(P0, &PAWPATCH_RECRUIT).unwrap();
    assert!(s.has_keyword(recruit, Keyword::Trample));
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P1,
        &HIGH_STRIDE,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    );
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let refused = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(cub)],
        },
        &ApplyFlags::NONE,
    );
    assert!(refused.is_err(), "other than that creature");
    let s = choose_targets(&s, P0, vec![Target::Object(recruit)]);
    let s = resolve_all(&s);
    assert_eq!(s.power(recruit), Some(3));
    assert_eq!(s.power(cub), Some(3), "High Stride's +1/+3");
}

/// Pawpatch Recruit: no other creature to target, or your own spell, and
/// nothing happens.
#[test]
fn pawpatch_recruit_ignores_your_own_spells_and_needs_another_target() {
    // Targeted alone by an opponent: no legal target for the trigger.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[PAWPATCH_RECRUIT])
        .hand(P1, &[HIGH_STRIDE])
        .mana(P1, ManaType::Green, 1)
        .build();
    let recruit = s.find_on_battlefield(P0, &PAWPATCH_RECRUIT).unwrap();
    let s = cast(
        &s,
        P1,
        &HIGH_STRIDE,
        vec![Target::Object(recruit)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "only the spell");
    // Your own spell doesn't trigger it.
    let s = Scenario::new()
        .battlefield(P0, &[PAWPATCH_RECRUIT, BEAR_CUB])
        .hand(P0, &[HIGH_STRIDE])
        .mana(P0, ManaType::Green, 1)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P0,
        &HIGH_STRIDE,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);
    assert!(s.pending.is_none());
}

/// Pawpatch Recruit with offspring: a 1/1 token copy (with trample) too.
#[test]
fn pawpatch_recruit_offspring_makes_a_token_copy() {
    let s = Scenario::new()
        .hand(P0, &[PAWPATCH_RECRUIT])
        .mana(P0, ManaType::Green, 3)
        .build();
    let mut paid = Payment::from_pool();
    paid.additional.push(AdditionalCost::Offspring(0));
    let s = resolve_all(&cast(&s, P0, &PAWPATCH_RECRUIT, vec![], paid));
    let all = s.find_all_on_battlefield(P0, &PAWPATCH_RECRUIT);
    assert_eq!(all.len(), 2);
    let token = all
        .into_iter()
        .find(|id| s.object(*id).unwrap().card.is_token)
        .unwrap();
    assert_eq!((s.power(token), s.toughness(token)), (Some(1), Some(1)));
    assert!(s.has_keyword(token, Keyword::Trample));
}

/// Peerless Recycling: "Gift a card. Return target permanent card from your
/// graveyard to your hand. If the gift was promised, instead return two
/// target permanent cards from your graveyard to your hand."
#[test]
fn peerless_recycling_returns_one_or_two_permanent_cards() {
    let s = Scenario::new()
        .hand(P0, &[PEERLESS_RECYCLING])
        .graveyard(P0, &[BEAR_CUB, GRIZZLY_BEARS, UNSUMMON])
        .library(P1, &[FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let unsummon = s.find_in_graveyard(P0, &UNSUMMON).unwrap();
    let one = |t: ObjectId| vec![Target::Object(t)];
    assert!(
        try_cast(
            &s,
            P0,
            &PEERLESS_RECYCLING,
            one(unsummon),
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(
        try_cast(
            &s,
            P0,
            &PEERLESS_RECYCLING,
            vec![Target::Object(cub), Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "two targets need the gift"
    );
    let plain = resolve_top(&cast(
        &s,
        P0,
        &PEERLESS_RECYCLING,
        one(cub),
        Payment::from_pool(),
    ));
    assert!(plain.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!(plain.player(P0).hand.len(), 1);
    assert_eq!(plain.player(P1).hand.len(), 0);
    assert!(
        try_cast(&s, P0, &PEERLESS_RECYCLING, one(cub), gift_payment()).is_err(),
        "the gift needs two targets"
    );
    let gifted = resolve_top(&cast(
        &s,
        P0,
        &PEERLESS_RECYCLING,
        vec![Target::Object(cub), Target::Object(bears)],
        gift_payment(),
    ));
    assert!(gifted.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(gifted.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(gifted.player(P1).hand.len(), 1, "the gift");
}

/// Polliwallop: "Affinity for Frogs. Target creature you control deals
/// damage equal to twice its power to target creature you don't control."
#[test]
fn polliwallop_deals_twice_power_and_costs_less_with_frogs() {
    let base = || {
        Scenario::new()
            .hand(P0, &[POLLIWALLOP])
            .battlefield(P0, &[BEAR_CUB])
            .permanent(P1, test_creature("Big Wall", &["Wall"], 0, 9))
    };
    let s = base().mana(P0, ManaType::Green, 4).build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let wall = s.find_on_battlefield_named(P1, "Big Wall").unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &POLLIWALLOP,
            vec![Target::Object(cub), Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &POLLIWALLOP,
        vec![Target::Object(cub), Target::Object(wall)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(wall).unwrap().damage, 4);
    // Two Frogs make it {1}{G}.
    let cheap = base()
        .battlefield(P0, &[THREE_TREE_SCRIBE, VALLEY_MIGHTCALLER])
        .mana(P0, ManaType::Green, 2)
        .build();
    let cub = cheap.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let wall = cheap.find_on_battlefield_named(P1, "Big Wall").unwrap();
    let cheap = resolve_top(&cast(
        &cheap,
        P0,
        &POLLIWALLOP,
        vec![Target::Object(cub), Target::Object(wall)],
        Payment::from_pool(),
    ));
    assert_eq!(cheap.object(wall).unwrap().damage, 4);
    // With no Frogs, two mana isn't enough.
    let short = base().mana(P0, ManaType::Green, 3).build();
    let cub = short.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let wall = short.find_on_battlefield_named(P1, "Big Wall").unwrap();
    assert!(
        try_cast(
            &short,
            P0,
            &POLLIWALLOP,
            vec![Target::Object(cub), Target::Object(wall)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Rust-Shield Rampager: "Offspring {2}. This creature can't be blocked by
/// creatures with power 2 or less."
#[test]
fn rust_shield_rampager_cant_be_blocked_by_small_creatures() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RUST_SHIELD_RAMPAGER])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .build();
    let rampager = s.find_on_battlefield(P0, &RUST_SHIELD_RAMPAGER).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&attack(&s, P0, &[rampager], P1));
    let bad = GameAction::declare_blockers(
        P1,
        vec![BlockDeclaration {
            blocker: bear,
            attacker: rampager,
        }],
    )
    .build();
    assert!(apply(&s, bad, &ApplyFlags::NONE).is_err());
    let s = block(&s, P1, angel, rampager);
    assert_eq!(s.turn.step, Step::DeclareBlockers);
}

/// Rust-Shield Rampager with offspring: a 1/1 token copy.
#[test]
fn rust_shield_rampager_offspring_makes_a_one_one_copy() {
    let s = Scenario::new()
        .hand(P0, &[RUST_SHIELD_RAMPAGER])
        .mana(P0, ManaType::Green, 6)
        .build();
    let mut paid = Payment::from_pool();
    paid.additional.push(AdditionalCost::Offspring(0));
    let s = resolve_all(&cast(&s, P0, &RUST_SHIELD_RAMPAGER, vec![], paid));
    let all = s.find_all_on_battlefield(P0, &RUST_SHIELD_RAMPAGER);
    assert_eq!(all.len(), 2);
    let token = all
        .into_iter()
        .find(|id| s.object(*id).unwrap().card.is_token)
        .unwrap();
    assert_eq!((s.power(token), s.toughness(token)), (Some(1), Some(1)));
}

/// Scrapshooter: "Gift a card. Reach. When this creature enters, if the gift
/// was promised, destroy target artifact or enchantment an opponent
/// controls."
#[test]
fn scrapshooter_destroys_only_if_the_gift_was_promised() {
    let setup = || {
        Scenario::new()
            .hand(P0, &[SCRAPSHOOTER])
            .permanent(P1, food())
            .permanent(P0, food())
            .library(P1, &[FOREST])
            .mana(P0, ManaType::Green, 3)
            .build()
    };
    let s = setup();
    let theirs = s.find_on_battlefield_named(P1, "Food Token").unwrap();
    let plain = resolve_all(&cast(&s, P0, &SCRAPSHOOTER, vec![], Payment::from_pool()));
    let shooter = plain.find_on_battlefield(P0, &SCRAPSHOOTER).unwrap();
    assert!(plain.has_keyword(shooter, Keyword::Reach));
    assert_eq!(
        named(&plain, P1, "Food Token"),
        1,
        "no gift, no destruction"
    );
    assert_eq!(plain.player(P1).hand.len(), 0);
    let gifted = resolve_with_targets(
        &cast(&s, P0, &SCRAPSHOOTER, vec![], gift_payment()),
        P0,
        vec![Target::Object(theirs)],
    );
    assert_eq!(named(&gifted, P1, "Food Token"), 0);
    assert_eq!(named(&gifted, P0, "Food Token"), 1, "an opponent's only");
    assert_eq!(gifted.player(P1).hand.len(), 1, "they draw the gift");
}

/// Season of Gathering: "{P} — Put a +1/+1 counter on a creature you
/// control. It gains vigilance and trample until end of turn."
#[test]
fn season_of_gathering_puts_a_counter_and_gives_keywords() {
    let s = Scenario::new()
        .hand(P0, &[SEASON_OF_GATHERING])
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Green, 6)
        .build();
    let season = s.find_in_hand(P0, &SEASON_OF_GATHERING).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, season)
            .payment(Payment::from_pool())
            .modes(vec![0])
            .build(),
    ));
    assert!(
        offered_cards(&s)
            .iter()
            .all(|id| s.object(*id).unwrap().controller == P0)
    );
    let s = choose(&s, P0, vec![cub]);
    assert_eq!(s.power(cub), Some(3));
    assert!(s.has_keyword(cub, Keyword::Vigilance));
    assert!(s.has_keyword(cub, Keyword::Trample));
}

/// Season of Gathering: "{P}{P} — Choose artifact or enchantment. Destroy all
/// permanents of the chosen type."
#[test]
fn season_of_gathering_destroys_all_of_the_chosen_type() {
    let setup = || {
        Scenario::new()
            .hand(P0, &[SEASON_OF_GATHERING])
            .permanent(P0, food())
            .permanent(P1, food())
            .permanent(
                P1,
                CardDefinition::enchantment(OracleId::new("Test Aura"), "Test Aura", "{0}"),
            )
            .battlefield(P1, &[BEAR_CUB])
            .mana(P0, ManaType::Green, 6)
            .build()
    };
    let cast_modes = |s: &GameState, modes: Vec<usize>| {
        let season = s.find_in_hand(P0, &SEASON_OF_GATHERING).unwrap();
        resolve_top(&act(
            s,
            GameAction::cast(P0, season)
                .payment(Payment::from_pool())
                .modes(modes)
                .build(),
        ))
    };
    let artifacts = option(&cast_modes(&setup(), vec![1]), P0, 0);
    assert_eq!(
        named(&artifacts, P0, "Food Token") + named(&artifacts, P1, "Food Token"),
        0
    );
    assert_eq!(named(&artifacts, P1, "Test Aura"), 1);
    assert_eq!(named(&artifacts, P1, "Bear Cub"), 1);
    let enchantments = option(&cast_modes(&setup(), vec![1]), P0, 1);
    assert_eq!(named(&enchantments, P1, "Test Aura"), 0);
    assert_eq!(named(&enchantments, P0, "Food Token"), 1);
}

/// Season of Gathering: "{P}{P}{P} — Draw cards equal to the greatest power
/// among creatures you control." A {P}{P}{P} and a {P}{P} make the five.
#[test]
fn season_of_gathering_draws_for_the_greatest_power() {
    let s = Scenario::new()
        .hand(P0, &[SEASON_OF_GATHERING])
        .battlefield(P0, &[BEAR_CUB, SERRA_ANGEL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST; 6])
        .mana(P0, ManaType::Green, 6)
        .build();
    let season = s.find_in_hand(P0, &SEASON_OF_GATHERING).unwrap();
    let over = apply(
        &s,
        GameAction::cast(P0, season)
            .payment(Payment::from_pool())
            .modes(vec![2, 2])
            .build(),
        &ApplyFlags::NONE,
    );
    assert!(over.is_err(), "six {{P}}");
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, season)
            .payment(Payment::from_pool())
            .modes(vec![2])
            .build(),
    ));
    assert_eq!(s.player(P0).hand.len(), 4, "Serra Angel's power");
}

/// The index of a permanent's mana ability.
fn mana_index(s: &GameState, id: ObjectId) -> usize {
    s.abilities_of(id)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .expect("a mana ability")
}

/// Stickytongue Sentinel: "Reach. When this creature enters, return up to
/// one other target permanent you control to its owner's hand."
#[test]
fn stickytongue_sentinel_bounces_another_permanent_of_yours() {
    let setup = || {
        Scenario::new()
            .hand(P0, &[STICKYTONGUE_SENTINEL])
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Green, 3)
            .build()
    };
    let s = setup();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let entered = resolve_top(&cast(
        &s,
        P0,
        &STICKYTONGUE_SENTINEL,
        vec![],
        Payment::from_pool(),
    ));
    let sentinel = entered
        .find_on_battlefield(P0, &STICKYTONGUE_SENTINEL)
        .unwrap();
    assert!(entered.has_keyword(sentinel, Keyword::Reach));
    for bad in [sentinel, bears] {
        let refused = apply(
            &entered,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bad)],
            },
            &ApplyFlags::NONE,
        );
        assert!(refused.is_err(), "another permanent you control");
    }
    let s = resolve_top(&choose_targets(&entered, P0, vec![Target::Object(cub)]));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    // "Up to one": none is fine.
    let s = resolve_top(&choose_targets(&entered, P0, vec![]));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// Stocking the Pantry: "Whenever you put one or more +1/+1 counters on a
/// creature you control, put a supply counter on this enchantment. {2},
/// Remove a supply counter from this enchantment: Draw a card."
#[test]
fn stocking_the_pantry_stocks_up_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[SUNSHOWER_DRUID])
        .battlefield(P0, &[STOCKING_THE_PANTRY, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Green, 5)
        .build();
    let pantry = s.find_on_battlefield(P0, &STOCKING_THE_PANTRY).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let supply = CounterKind::Named("supply".into());
    let cast_druid = |target| {
        let s = resolve_top(&cast(
            &s,
            P0,
            &SUNSHOWER_DRUID,
            vec![],
            Payment::from_pool(),
        ));
        resolve_with_targets(&s, P0, vec![Target::Object(target)])
    };
    // A counter on an opponent's creature isn't "a creature you control".
    let theirs = cast_druid(bears);
    assert_eq!(theirs.object(pantry).unwrap().counter(&supply), 0);
    let mine = cast_druid(cub);
    assert_eq!(mine.object(pantry).unwrap().counter(&supply), 1);
    let index = ability_index(&mine, pantry, "Draw a card");
    assert!(
        activate(&theirs, P0, pantry, index, vec![], Payment::from_pool()).is_err(),
        "no supply counter to remove"
    );
    let hand = mine.player(P0).hand.len();
    let drawn =
        resolve_top(&activate(&mine, P0, pantry, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(drawn.player(P0).hand.len(), hand + 1);
    assert_eq!(drawn.object(pantry).unwrap().counter(&supply), 0);
}

/// Sunshower Druid: "When this creature enters, put a +1/+1 counter on
/// target creature and you gain 1 life."
#[test]
fn sunshower_druid_puts_a_counter_on_any_creature_and_gains_life() {
    let s = Scenario::new()
        .hand(P0, &[SUNSHOWER_DRUID])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let life = s.player(P0).life;
    let s = resolve_top(&cast(
        &s,
        P0,
        &SUNSHOWER_DRUID,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(s.power(bears), Some(3));
    assert_eq!(s.player(P0).life, life + 1);
}

/// Tender Wildguide: "Offspring {2}. {T}: Add one mana of any color. {T}:
/// Put a +1/+1 counter on this creature."
#[test]
fn tender_wildguide_taps_for_mana_or_a_counter() {
    let s = Scenario::new().battlefield(P0, &[TENDER_WILDGUIDE]).build();
    let guide = s.find_on_battlefield(P0, &TENDER_WILDGUIDE).unwrap();
    let mana = mana_index(&s, guide);
    let blue = activate_for_mana(&s, P0, guide, mana, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(blue.player(P0).mana_pool.get(ManaType::Blue), 1);
    let index = ability_index(&s, guide, "+1/+1 counter");
    let grown = resolve_top(&activate(&s, P0, guide, index, vec![], Payment::default()).unwrap());
    assert_eq!(grown.power(guide), Some(3));
}

/// Tender Wildguide with offspring: a 1/1 token copy that has the abilities.
#[test]
fn tender_wildguide_offspring_makes_a_one_one_copy() {
    let s = Scenario::new()
        .hand(P0, &[TENDER_WILDGUIDE])
        .mana(P0, ManaType::Green, 4)
        .build();
    let mut paid = Payment::from_pool();
    paid.additional.push(AdditionalCost::Offspring(0));
    let s = resolve_all(&cast(&s, P0, &TENDER_WILDGUIDE, vec![], paid));
    let all = s.find_all_on_battlefield(P0, &TENDER_WILDGUIDE);
    assert_eq!(all.len(), 2);
    let token = all
        .into_iter()
        .find(|id| s.object(*id).unwrap().card.is_token)
        .unwrap();
    assert_eq!((s.power(token), s.toughness(token)), (Some(1), Some(1)));
    assert!(!s.abilities_of(token).is_empty());
}

/// Three Tree Rootweaver: "{T}: Add one mana of any color."
#[test]
fn three_tree_rootweaver_taps_for_any_color() {
    let s = Scenario::new()
        .battlefield(P0, &[THREE_TREE_ROOTWEAVER])
        .build();
    let weaver = s.find_on_battlefield(P0, &THREE_TREE_ROOTWEAVER).unwrap();
    let mana = mana_index(&s, weaver);
    for color in [ManaType::Red, ManaType::White] {
        let s = activate_for_mana(&s, P0, weaver, mana, Payment::default(), color).unwrap();
        assert_eq!(s.player(P0).mana_pool.get(color), 1);
        assert!(s.object(weaver).unwrap().tapped);
    }
}

/// Treeguard Duo: "When this creature enters, until end of turn, target
/// creature you control gains vigilance and gets +X/+X, where X is the
/// number of creatures you control."
#[test]
fn treeguard_duo_pumps_by_your_creature_count() {
    let s = Scenario::new()
        .hand(P0, &[TREEGUARD_DUO])
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Green, 4)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(&s, P0, &TREEGUARD_DUO, vec![], Payment::from_pool()));
    let refused = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(angel)],
        },
        &ApplyFlags::NONE,
    );
    assert!(refused.is_err(), "a creature you control");
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert_eq!(s.power(cub), Some(5), "three creatures");
    assert_eq!(s.toughness(cub), Some(5));
    assert!(s.has_keyword(cub, Keyword::Vigilance));
}

/// Valley Mightcaller: "Trample. Whenever another Frog, Rabbit, Raccoon, or
/// Squirrel you control enters, put a +1/+1 counter on this creature."
#[test]
fn valley_mightcaller_grows_for_its_friends() {
    let mut s = Scenario::new()
        .battlefield(P0, &[VALLEY_MIGHTCALLER])
        .card_in_hand(P0, test_creature("Test Frog", &["Frog"], 1, 1))
        .card_in_hand(P0, test_creature("Test Rabbit", &["Rabbit"], 1, 1))
        .card_in_hand(P0, test_creature("Test Raccoon", &["Raccoon"], 1, 1))
        .card_in_hand(P0, test_creature("Test Squirrel", &["Squirrel"], 1, 1))
        .card_in_hand(P0, test_creature("Test Bear", &["Bear"], 2, 2))
        .build();
    let caller = s.find_on_battlefield(P0, &VALLEY_MIGHTCALLER).unwrap();
    assert!(s.has_keyword(caller, Keyword::Trample));
    s = resolve_all(&cast_named(&s, P0, "Test Bear"));
    assert_eq!(s.power(caller), Some(1), "not one of its types");
    for (i, name) in ["Test Frog", "Test Rabbit", "Test Raccoon", "Test Squirrel"]
        .iter()
        .enumerate()
    {
        s = resolve_all(&cast_named(&s, P0, name));
        assert_eq!(s.power(caller), Some(2 + i as i32), "{name}");
    }
}

/// Valley Mightcaller: an opponent's Frog doesn't count.
#[test]
fn valley_mightcaller_ignores_opposing_creatures() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[VALLEY_MIGHTCALLER])
        .card_in_hand(P1, test_creature("Test Frog", &["Frog"], 1, 1))
        .build();
    let caller = s.find_on_battlefield(P0, &VALLEY_MIGHTCALLER).unwrap();
    let frog = s.find_in_hand_named(P1, "Test Frog").unwrap();
    let s = resolve_all(&cast_from(&s, P1, frog, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(caller), Some(1));
}

/// Wear Down: "Gift a card. Destroy target artifact or enchantment. If the
/// gift was promised, instead destroy two target artifacts and/or
/// enchantments."
#[test]
fn wear_down_destroys_one_or_two() {
    let s = Scenario::new()
        .hand(P0, &[WEAR_DOWN])
        .permanent(P1, food())
        .permanent(P1, food())
        .permanent(
            P1,
            CardDefinition::enchantment(OracleId::new("Test Aura"), "Test Aura", "{0}"),
        )
        .battlefield(P1, &[BEAR_CUB])
        .library(P1, &[FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let foods: Vec<ObjectId> = s
        .permanents_controlled_by(P1)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == "Food Token")
        .collect();
    let aura = s.find_on_battlefield_named(P1, "Test Aura").unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let t = |ids: &[ObjectId]| ids.iter().map(|i| Target::Object(*i)).collect::<Vec<_>>();
    assert!(try_cast(&s, P0, &WEAR_DOWN, t(&[cub]), Payment::from_pool()).is_err());
    assert!(
        try_cast(
            &s,
            P0,
            &WEAR_DOWN,
            t(&[foods[0], aura]),
            Payment::from_pool()
        )
        .is_err(),
        "two targets need the gift"
    );
    let one = resolve_top(&cast(&s, P0, &WEAR_DOWN, t(&[aura]), Payment::from_pool()));
    assert_eq!(named(&one, P1, "Test Aura"), 0);
    assert_eq!(named(&one, P1, "Food Token"), 2);
    assert_eq!(one.player(P1).hand.len(), 0);
    assert!(try_cast(&s, P0, &WEAR_DOWN, t(&[aura]), gift_payment()).is_err());
    let two = resolve_top(&cast(
        &s,
        P0,
        &WEAR_DOWN,
        t(&[foods[0], aura]),
        gift_payment(),
    ));
    assert_eq!(named(&two, P1, "Test Aura"), 0);
    assert_eq!(named(&two, P1, "Food Token"), 1);
    assert_eq!(two.player(P1).hand.len(), 1, "they draw the gift");
}

/// Colossification: "Enchant creature. When this Aura enters, tap enchanted
/// creature. Enchanted creature gets +20/+20."
#[test]
fn colossification_taps_and_pumps_the_enchanted_creature() {
    let s = Scenario::new()
        .hand(P0, &[COLOSSIFICATION])
        .battlefield(P1, &[BEAR_CUB])
        .permanent(P1, food())
        .mana(P0, ManaType::Green, 7)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let food_id = s.find_on_battlefield_named(P1, "Food Token").unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &COLOSSIFICATION,
            vec![Target::Object(food_id)],
            Payment::from_pool()
        )
        .is_err(),
        "enchant creature"
    );
    let s = resolve_all(&cast(
        &s,
        P0,
        &COLOSSIFICATION,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(s.object(cub).unwrap().tapped);
    assert_eq!(s.power(cub), Some(22));
    assert_eq!(s.toughness(cub), Some(22));
}

/// Overprotect: "Target creature you control gets +3/+3 and gains trample,
/// hexproof, and indestructible until end of turn."
#[test]
fn overprotect_pumps_and_protects_your_creature() {
    let s = Scenario::new()
        .hand(P0, &[OVERPROTECT])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &OVERPROTECT,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "a creature you control"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &OVERPROTECT,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(cub), Some(5));
    assert_eq!(s.toughness(cub), Some(5));
    for k in [Keyword::Trample, Keyword::Hexproof, Keyword::Indestructible] {
        assert!(s.has_keyword(cub, k));
    }
}

/// Mistbreath Elder with two other creatures: its controller chooses which
/// one returns; the other stays.
#[test]
fn mistbreath_elder_lets_you_choose_which_creature_returns() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[MISTBREATH_ELDER, BEAR_CUB, GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let elder = s.find_on_battlefield(P0, &MISTBREATH_ELDER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let s = resolve_top(&s);
    let candidates = offered_cards(&s);
    assert!(!candidates.contains(&elder), "another creature");
    assert_eq!(candidates.len(), 2);
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert_eq!(s.power(elder), Some(3));
}

/// Stocking the Pantry: "Whenever you put one or more +1/+1 counters on a
/// creature you control" triggers once for each creature given counters
/// at the same time (Basri's Solidarity on two creatures: two supply
/// counters).
#[test]
fn stocking_the_pantry_triggers_for_each_creature() {
    let s = Scenario::new()
        .hand(P0, &[BASRIS_SOLIDARITY])
        .battlefield(P0, &[STOCKING_THE_PANTRY, BEAR_CUB, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .build();
    let pantry = s.find_on_battlefield(P0, &STOCKING_THE_PANTRY).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BASRIS_SOLIDARITY,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_all(&s);
    assert_eq!(
        s.object(pantry)
            .unwrap()
            .counter(&CounterKind::Named("supply".into())),
        2
    );
}

/// Fecund Greenshell: "Whenever this creature or another creature you
/// control with toughness greater than its power enters": the toughness
/// test is only about the other creatures, so it triggers for itself as a
/// 7/6 (a +3/+0 anthem).
#[test]
fn fecund_greenshell_triggers_for_itself_whatever_its_size() {
    let anthem = CardDefinition::enchantment(OracleId::new("Sharp Claws"), "Sharp Claws", "{0}")
        .with_ability(Ability::anthem(
            ObjectFilter::creature().you_control(),
            3,
            0,
        ));
    let s = Scenario::new()
        .permanent(P0, anthem)
        .hand(P0, &[FECUND_GREENSHELL])
        .library(P0, &[BEAR_CUB, FOREST])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &FECUND_GREENSHELL,
        vec![],
        Payment::from_pool(),
    ));
    let shell = s.find_on_battlefield(P0, &FECUND_GREENSHELL).unwrap();
    assert_eq!(s.power(shell), Some(7));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
}

/// Cache Grab: "If you control a Squirrel" counts a noncreature Squirrel
/// permanent (a changeling artifact).
#[test]
fn cache_grab_makes_a_food_for_a_noncreature_squirrel() {
    let s = Scenario::new()
        .hand(P0, &[CACHE_GRAB])
        .battlefield(P0, &[FIRDOCH_CORE])
        .library(P0, &[BEAR_CUB, FOREST, ISLAND, MOUNTAIN, FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &CACHE_GRAB, vec![], Payment::from_pool()));
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_on_battlefield_named(P0, "Food Token").is_some());
}

/// Valley Mightcaller: "another Frog, Rabbit, Raccoon, or Squirrel you
/// control" entering is any permanent of those types, not only a creature.
#[test]
fn valley_mightcaller_grows_for_a_noncreature_frog() {
    let s = Scenario::new()
        .battlefield(P0, &[VALLEY_MIGHTCALLER])
        .hand(P0, &[FIRDOCH_CORE])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let caller = s.find_on_battlefield(P0, &VALLEY_MIGHTCALLER).unwrap();
    let power = s.power(caller).unwrap();
    let s = resolve_top(&cast(&s, P0, &FIRDOCH_CORE, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(s.power(caller), Some(power + 1));
}
