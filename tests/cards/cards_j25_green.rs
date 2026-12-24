//! Foundations Jumpstart (J25): green cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

// ----- Somberwald Beastmaster --------------------------------------------------------------

#[test]
fn somberwald_beastmaster_brings_deathtouching_tokens() {
    let s = Scenario::new()
        .hand(P0, &[SOMBERWALD_BEASTMASTER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 7)
        .build();
    let s = resolve_top(&play(&s, P0, &SOMBERWALD_BEASTMASTER, vec![]));
    let mut tokens: Vec<(String, (i32, i32))> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.oracle_id.is_some())
        .filter(|o| s.has_keyword(o.id, Keyword::Deathtouch))
        .map(|o| (o.card.name.clone(), pt(&s, o.id)))
        .collect();
    tokens.sort();
    let expected = [
        ("Beast Token".to_string(), (3, 3)),
        ("Beast Token".to_string(), (4, 4)),
        ("Wolf Token".to_string(), (2, 2)),
    ];
    assert_eq!(tokens, expected);
    for card in [GRIZZLY_BEARS, SOMBERWALD_BEASTMASTER] {
        assert!(!s.has_keyword(bf(&s, P0, &card), Keyword::Deathtouch));
    }
}

/// One instruction creates the three tokens, so they enter together (rule
/// 111.1): "one or more tokens you control enter" happens once.
#[test]
fn somberwald_beastmasters_tokens_enter_together() {
    let s = Scenario::new()
        .hand(P0, &[SOMBERWALD_BEASTMASTER])
        .battlefield(P0, &[KAMBAL_PROFITEERING_MAYOR])
        .mana(P0, ManaType::Green, 7)
        .build();
    let s = resolve_stack(&play(&s, P0, &SOMBERWALD_BEASTMASTER, vec![]));
    assert_eq!(s.player(P1).life, 19);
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

fn paid(s: &GameState) -> GameState {
    pay(s, P0, Some(Payment::from_pool()))
}

// ----- Braulios of Pheres Band ---------------------------------------------------

/// "Braulios's power and toughness are each equal to the number of lands you
/// control. Whenever Braulios attacks, draw a card, then you may put a land
/// card from your hand onto the battlefield."
#[test]
fn braulios_of_pheres_band_draws_and_ramps() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BRAULIOS_OF_PHERES_BAND, FOREST, FOREST, FOREST])
        .battlefield(P1, &[FOREST])
        .hand(P0, &[GRIZZLY_BEARS])
        .library(P0, &[ISLAND])
        .build();
    let braulios = bf(&s, P0, &BRAULIOS_OF_PHERES_BAND);
    assert_eq!(pt(&s, braulios), (3, 3));
    let s = resolve_top(&attack(&s, P0, &[braulios], P1));
    // The land just drawn may be the one.
    let island = s.find_in_hand(P0, &ISLAND).expect("drawn first");
    let no = choose(&s, P0, vec![]);
    assert_eq!(pt(&no, braulios), (3, 3));
    let bears = GameAction::ChooseObjects {
        player: P0,
        objects: vec![s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap()],
    };
    assert!(apply(&s, bears, &ApplyFlags::NONE).is_err());
    let s = choose(&s, P0, vec![island]);
    assert!(!s.object(bf(&s, P0, &ISLAND)).unwrap().tapped);
    assert_eq!(pt(&s, braulios), (4, 4));
}

// ----- Dionus, Elvish Archdruid --------------------------------------------------

/// "Elves you control have "Whenever this creature becomes tapped during your
/// turn, untap it and put a +1/+1 counter on it. This ability triggers only
/// once each turn.""
#[test]
fn dionus_elvish_archdruid_untaps_each_elf_once_a_turn() {
    let s = attacking(&[
        DIONUS_ELVISH_ARCHDRUID,
        ELVISH_WARRIOR,
        GRIZZLY_BEARS,
        LLANOWAR_ELVES,
    ])
    .build();
    let warrior = bf(&s, P0, &ELVISH_WARRIOR);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[warrior, bears], P1);
    assert_eq!(s.stack.len(), 1, "the Elf's, not the Bear's");
    let s = resolve_top(&s);
    assert!(!s.object(warrior).unwrap().tapped);
    assert!(s.object(bears).unwrap().tapped);
    assert_eq!(plus_counters(&s, warrior), 1);
    // Each Elf has its own: Llanowar Elves twice, but only the first time.
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    let tap = |s: &GameState| act(s, GameAction::activate(P0, elves, 0).build());
    let s = resolve_top(&tap(&s));
    assert!(!s.object(elves).unwrap().tapped);
    let s = tap(&s);
    assert!(s.stack.is_empty());
    assert!(s.object(elves).unwrap().tapped);
    assert_eq!(plus_counters(&s, elves), 1);
}

/// "during your turn": not on an opponent's.
#[test]
fn dionus_elvish_archdruid_does_nothing_on_an_opponents_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[DIONUS_ELVISH_ARCHDRUID, LLANOWAR_ELVES])
        .build();
    let s = act(&s, GameAction::pass(P1));
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    let s = act(&s, GameAction::activate(P0, elves, 0).build());
    assert!(s.stack.is_empty());
    assert!(s.object(elves).unwrap().tapped);
}

// ----- Go Forth ------------------------------------------------------------------

/// "Choose one — Search your library for a basic land card, reveal it, put it
/// into your hand, then shuffle; or target creature gets +2/+2 until end of
/// turn."
#[test]
fn go_forth_fetches_or_pumps() {
    let s = plenty(
        Scenario::new()
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[GO_FORTH])
            .library(P0, &[HILL_GIANT, FOREST]),
        P0,
    )
    .build();
    let mode = |targets, m| {
        resolve_top(&cast_mode(
            &s,
            P0,
            &GO_FORTH,
            targets,
            Payment::from_pool(),
            Some(m),
        ))
    };
    let fetched = mode(vec![], 0);
    let forest = find_in_library(&fetched, P0, &FOREST).unwrap();
    let fetched = choose(&fetched, P0, vec![forest]);
    assert!(fetched.find_in_hand(P0, &FOREST).is_some());
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let pumped = mode(vec![Target::Object(bears)], 1);
    assert_eq!(pt(&pumped, bears), (4, 4));
}

// ----- Hungry Megasloth ----------------------------------------------------------

/// "{2}, {T}: Put a +1/+1 counter on this creature."
#[test]
fn hungry_megasloth_grows() {
    let s = plenty(Scenario::new().battlefield(P0, &[HUNGRY_MEGASLOTH]), P0).build();
    let sloth = bf(&s, P0, &HUNGRY_MEGASLOTH);
    let eat = |s: &GameState| use_ability(s, P0, &HUNGRY_MEGASLOTH, "+1/+1 counter", vec![]);
    let s = resolve_top(&eat(&s).unwrap());
    assert_eq!(pt(&s, sloth), (4, 4));
    assert!(eat(&s).is_err(), "it's tapped");
}

// ----- Hurska Sweet-Tooth --------------------------------------------------------

/// "Whenever Hurska attacks, create a Food token."
#[test]
fn hurska_sweet_tooth_makes_food() {
    let s = attacking(&[HURSKA_SWEET_TOOTH]).build();
    let hurska = bf(&s, P0, &HURSKA_SWEET_TOOTH);
    let s = resolve_top(&attack(&s, P0, &[hurska], P1));
    assert_eq!(tokens_named(&s, P0, "Food Token").len(), 1);
}

/// "Whenever you gain life, you may pay {G/W}. When you do, target creature
/// gets +X/+X until end of turn, where X is the amount of life you gained."
#[test]
fn hurska_sweet_tooth_turns_life_into_size() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[HURSKA_SWEET_TOOTH])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[ANGELS_MERCY]),
        P0,
    )
    .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&resolve_top(&cast_pool(&s, &ANGELS_MERCY, vec![])));
    assert!(pay(&s, P0, None).stack.is_empty());
    let s = choose_targets(&paid(&s), P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    assert_eq!(pt(&s, bears), (9, 9));
}

// ----- Razorgrass Invoker --------------------------------------------------------

/// "{8}: This creature and up to one other target creature each get +3/+3
/// until end of turn."
#[test]
fn razorgrass_invoker_pumps_itself_and_up_to_one_other() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[RAZORGRASS_INVOKER])
            .battlefield(P1, &[GRIZZLY_BEARS]),
        P0,
    )
    .build();
    let invoker = bf(&s, P0, &RAZORGRASS_INVOKER);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let invoke = |t: Vec<Target>| use_ability(&s, P0, &RAZORGRASS_INVOKER, "{8}", t);
    assert!(invoke(vec![Target::Object(invoker)]).is_err());
    let alone = resolve_top(&invoke(vec![]).unwrap());
    assert_eq!(pt(&alone, invoker), (7, 6));
    assert_eq!(pt(&alone, bears), (2, 2));
    let both = resolve_top(&invoke(vec![Target::Object(bears)]).unwrap());
    assert_eq!(pt(&both, invoker), (7, 6));
    assert_eq!(pt(&both, bears), (5, 5));
}

// ----- Saurian Symbiote ----------------------------------------------------------

/// "When this creature enters, choose one — Put a +1/+1 counter on this
/// creature; or create a 1/1 green Saproling creature token."
#[test]
fn saurian_symbiote_grows_or_makes_a_saproling() {
    let s = plenty(Scenario::new().hand(P0, &[SAURIAN_SYMBIOTE]), P0).build();
    let s = play(&s, P0, &SAURIAN_SYMBIOTE, vec![]);
    let symbiote = bf(&s, P0, &SAURIAN_SYMBIOTE);
    let grown = resolve_top(&option(&s, P0, 0));
    assert_eq!(pt(&grown, symbiote), (3, 4));
    assert!(tokens_named(&grown, P0, "Saproling Token").is_empty());
    let made = resolve_top(&option(&s, P0, 1));
    assert_eq!(pt(&made, symbiote), (2, 3));
    assert_eq!(tokens_named(&made, P0, "Saproling Token").len(), 1);
}

// ----- Scythecat Cub -------------------------------------------------------------

/// "Landfall — Whenever a land you control enters, put a +1/+1 counter on
/// target creature you control. If this is the second time this ability has
/// resolved this turn, double the number of +1/+1 counters on that creature
/// instead."
#[test]
fn scythecat_cub_doubles_the_second_time_only() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[SCYTHECAT_CUB, GRIZZLY_BEARS])
            .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 2)
            .hand(P0, &[RAMPANT_GROWTH, RAMPANT_GROWTH, RAMPANT_GROWTH])
            .library(P0, &[FOREST, FOREST, FOREST]),
        P0,
    )
    .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let land = |s: &GameState| {
        let s = play(s, P0, &RAMPANT_GROWTH, vec![]);
        let forest = find_in_library(&s, P0, &FOREST).unwrap();
        let s = choose(&s, P0, vec![forest]);
        resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]))
    };
    let s = land(&s);
    assert_eq!(plus_counters(&s, bears), 3);
    let s = land(&s);
    assert_eq!(plus_counters(&s, bears), 6);
    let s = land(&s);
    assert_eq!(plus_counters(&s, bears), 7);
}

// ----- Slimy Piper ---------------------------------------------------------------

/// "Whenever this creature attacks, it gets +1/+1 until end of turn. If you
/// control four or more creatures, it gets +2/+2 and gains indestructible
/// until end of turn instead."
#[test]
fn slimy_piper_plays_for_a_crowd() {
    let attack_among = |others: &[OracleId]| {
        let s = attacking(&[SLIMY_PIPER])
            .battlefield(P0, others)
            .battlefield(P1, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
            .build();
        let piper = bf(&s, P0, &SLIMY_PIPER);
        let s = resolve_top(&attack(&s, P0, &[piper], P1));
        (pt(&s, piper), s.has_keyword(piper, Keyword::Indestructible))
    };
    assert_eq!(attack_among(&[GRIZZLY_BEARS; 2]), ((3, 2), false));
    assert_eq!(attack_among(&[GRIZZLY_BEARS; 3]), ((4, 3), true));
}

// ----- Slinza, the Spiked Stampede -----------------------------------------------

/// "Beast spells you cast cost {2} less to cast. Each other Beast creature
/// you control enters with an additional +1/+1 counter on it. Whenever Slinza
/// or another creature with power 4 or greater enters, you may pay {1}{R/G}.
/// When you do, Slinza fights target creature you don't control."
#[test]
fn slinza_the_spiked_stampede_leads_beasts() {
    let s = Scenario::new()
        .battlefield(P0, &[SLINZA_THE_SPIKED_STAMPEDE])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[HUNGRY_MEGASLOTH, HILL_GIANT])
        .mana(P0, ManaType::Green, 3)
        .build();
    // {2}{G} for {G}; it enters as a 4/4, so Slinza's trigger sees power 4.
    let s = play(&s, P0, &HUNGRY_MEGASLOTH, vec![]);
    let sloth = bf(&s, P0, &HUNGRY_MEGASLOTH);
    assert_eq!(pt(&s, sloth), (4, 4));
    let s = resolve_top(&s);
    let slinza = bf(&s, P0, &SLINZA_THE_SPIKED_STAMPEDE);
    assert_eq!(pt(&s, slinza), (5, 5));
    assert!(pay(&s, P0, None).stack.is_empty());
    let s = paid(&s);
    let own = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(sloth)],
    };
    assert!(apply(&s, own, &ApplyFlags::NONE).is_err());
    let s = match s.pending {
        Some(_) => {
            let giant = bf(&s, P1, &HILL_GIANT);
            choose_targets(&s, P0, vec![Target::Object(giant)])
        }
        None => s,
    };
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(s.object(slinza).unwrap().damage, 3);
}

/// It triggers for itself, for any player's big creature, not for a small one
/// (its rulings).
#[test]
fn slinza_the_spiked_stampede_sees_every_big_creature() {
    let s = plenty(
        Scenario::new()
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[SLINZA_THE_SPIKED_STAMPEDE, GLORY_SEEKER]),
        P0,
    )
    .build();
    let s = play(&s, P0, &SLINZA_THE_SPIKED_STAMPEDE, vec![]);
    assert_eq!(s.stack.len(), 1);
    assert_eq!(pt(&s, bf(&s, P0, &SLINZA_THE_SPIKED_STAMPEDE)), (5, 5));
    let s = pay(&resolve_top(&s), P0, None);
    assert!(play(&s, P0, &GLORY_SEEKER, vec![]).stack.is_empty());

    let s = plenty(
        Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[SLINZA_THE_SPIKED_STAMPEDE])
            .hand(P1, &[CRAW_WURM]),
        P1,
    )
    .build();
    let s = play(&s, P1, &CRAW_WURM, vec![]);
    assert_eq!(s.stack.len(), 1);
}

// ----- Spined Tyrranax -----------------------------------------------------------

/// "At the beginning of combat on your turn, you may pay {2}{G}. When you do,
/// put a +1/+1 counter on target creature. That creature gains trample until
/// end of turn."
#[test]
fn spined_tyrranax_sharpens_a_creature() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[SPINED_TYRRANAX, GRIZZLY_BEARS, FOREST, FOREST, FOREST],
        )
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
    assert!(pay(&s, P0, None).stack.is_empty());
    let lands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Forest")
        .map(|o| o.id)
        .collect();
    let s = pay(&s, P0, Some(Payment::tap(&lands)));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(plus_counters(&s, bears), 1);
    assert!(s.has_keyword(bears, Keyword::Trample));
}

// ----- Sutina, Speaker of the Tajuru ---------------------------------------------

/// "When Sutina enters, search your library for a basic land card, put it
/// onto the battlefield tapped, then shuffle."
#[test]
fn sutina_speaker_of_the_tajuru_finds_a_land() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[SUTINA_SPEAKER_OF_THE_TAJURU])
            .library(P0, &[FOREST, GRIZZLY_BEARS]),
        P0,
    )
    .build();
    let s = resolve_top(&play(&s, P0, &SUTINA_SPEAKER_OF_THE_TAJURU, vec![]));
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.object(bf(&s, P0, &FOREST)).unwrap().tapped);
}

/// "Whenever Sutina attacks, you may return a land you control to its owner's
/// hand. When you do, put a +1/+1 counter on target creature."
#[test]
fn sutina_speaker_of_the_tajuru_returns_a_land_to_grow_a_creature() {
    let s = attacking(&[SUTINA_SPEAKER_OF_THE_TAJURU, FOREST, ISLAND]).build();
    let sutina = bf(&s, P0, &SUTINA_SPEAKER_OF_THE_TAJURU);
    let s = resolve_top(&attack(&s, P0, &[sutina], P1));
    let no = option(&s, P0, 1);
    assert!(no.stack.is_empty() && no.player(P0).hand.is_empty());
    let s = option(&s, P0, 0);
    let island = bf(&s, P0, &ISLAND);
    let s = choose(&s, P0, vec![island]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(sutina)]));
    assert_eq!(plus_counters(&s, sutina), 1);

    // Without a land there's nothing to return.
    let s = attacking(&[SUTINA_SPEAKER_OF_THE_TAJURU]).build();
    let sutina = bf(&s, P0, &SUTINA_SPEAKER_OF_THE_TAJURU);
    let s = resolve_top(&attack(&s, P0, &[sutina], P1));
    assert!(s.pending.is_none() && s.stack.is_empty());
}

// ----- Woodland Liege ------------------------------------------------------------

/// "Whenever a Beast you control enters, draw a card."
#[test]
fn woodland_liege_draws_for_beasts() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[WOODLAND_LIEGE])
            .hand(P0, &[HUNGRY_MEGASLOTH, GRIZZLY_BEARS])
            .unknown_library(P0, 3),
        P0,
    )
    .build();
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    assert!(s.stack.is_empty());
    let s = resolve_top(&play(&s, P0, &HUNGRY_MEGASLOTH, vec![]));
    assert_eq!(s.player(P0).hand.len(), 1);
}
