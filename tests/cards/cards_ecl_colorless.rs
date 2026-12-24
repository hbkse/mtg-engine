//! Behaviour tests for the colorless Lorwyn Eclipsed (ECL) cards: each test
//! casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Changeling Wayfinder: "Changeling"; "When this creature enters, you may
/// search your library for a basic land card, reveal it, put it into your
/// hand, then shuffle."
#[test]
fn changeling_wayfinder_may_fetch_a_basic_land() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS])
        .library(P0, &[BEAR_CUB, FOREST])
        .hand(P0, &[CHANGELING_WAYFINDER])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &CHANGELING_WAYFINDER,
        vec![],
        Payment::tap(&plains),
    ));
    let wayfinder = s.find_on_battlefield(P0, &CHANGELING_WAYFINDER).unwrap();
    assert!(s.has_keyword(wayfinder, Keyword::Changeling));
    let s = resolve_top(&s);
    // Declining leaves the library alone.
    let declined = option(&s, P0, 0);
    assert!(declined.find_in_hand(P0, &FOREST).is_none());
    assert_eq!(declined.player(P0).library.len(), 2);
    let s = option(&s, P0, 1);
    let forest = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(&FOREST))
        .unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Rooftop Percher: "Flying"; "When this creature enters, exile up to two
/// target cards from graveyards. You gain 3 life."
#[test]
fn rooftop_percher_exiles_up_to_two_graveyard_cards_and_gains_life() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
        .graveyard(P0, &[BEAR_CUB])
        .graveyard(P1, &[GIANT_GROWTH])
        .hand(P0, &[ROOFTOP_PERCHER])
        .build();
    let bears = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let growth = s.find_in_graveyard(P1, &GIANT_GROWTH).unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ROOFTOP_PERCHER,
        vec![],
        Payment::tap(&plains),
    ));
    let percher = s.find_on_battlefield(P0, &ROOFTOP_PERCHER).unwrap();
    assert!(s.has_keyword(percher, Keyword::Flying));
    // Up to two: none is fine too.
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    assert_eq!(none.player(P0).life, 23);
    assert_eq!(none.player(P1).graveyard.len(), 1);
    let s = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Object(bears), Target::Object(growth)],
    ));
    assert!(s.player(P0).graveyard.is_empty());
    assert!(s.player(P1).graveyard.is_empty());
    assert_eq!(s.exile.len(), 2);
    assert_eq!(s.player(P0).life, 23);
}

fn two_soldiers() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-muster"), "Test Muster", "{0}").spell(
        vec![],
        Effect::CreateTokens {
            player: PlayerRef::Controller,
            token: Box::new(CardDefinition::creature_token(
                "Soldier",
                &[],
                &["Soldier"],
                1,
                1,
            )),
            count: Amount::Fixed(2),
            tapped: false,
            counters: vec![],
            attached_to: None,
        },
    )
}

fn muster(s: &GameState) -> GameState {
    let card = s.find_in_hand_named(P0, "Test Muster").unwrap();
    resolve_top(&cast_from(s, P0, card, vec![], Payment::default()).unwrap())
}

fn tokens_named(s: &GameState, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.card.is_token && o.card.name == name)
        .count()
}

/// Mirrormind Crown: attached to a creature, the first tokens you would
/// create each turn may be copies of the equipped creature instead.
#[test]
fn mirrormind_crown_makes_the_first_tokens_copies_of_the_equipped_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL])
        .attached(P0, &MIRRORMIND_CROWN, P0, &SERRA_ANGEL)
        .card_in_hand(P0, two_soldiers())
        .build();
    let s = muster(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::ApplyReplacement { .. },
            ..
        })
    ));
    let s = option(&s, P0, 1);
    assert_eq!(tokens_named(&s, "Serra Angel"), 2);
    assert_eq!(tokens_named(&s, "Soldier Token"), 0);
}

/// Mirrormind Crown does nothing while it isn't attached to a creature.
#[test]
fn mirrormind_crown_unattached_leaves_tokens_alone() {
    let s = Scenario::new()
        .battlefield(P0, &[MIRRORMIND_CROWN, SERRA_ANGEL])
        .card_in_hand(P0, two_soldiers())
        .build();
    let s = muster(&s);
    assert_eq!(s.pending, None);
    assert_eq!(tokens_named(&s, "Soldier Token"), 2);
}

/// Foraging Wickermaw: "{1}: Add one mana of any color. This creature
/// becomes that color until end of turn. Activate only once each turn."
/// The color is the one chosen as the mana ability was activated (605.3b);
/// it's colorless again next turn.
#[test]
fn foraging_wickermaw_becomes_the_color_of_its_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[FORAGING_WICKERMAW])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let maw = s.find_on_battlefield(P0, &FORAGING_WICKERMAW).unwrap();
    // Its abilities: the enters trigger, then the mana ability.
    let s = activate_for_mana(&s, P0, maw, 1, Payment::from_pool(), ManaType::Red).unwrap();
    assert_eq!(
        s.player(P0).mana_pool.total(),
        2,
        "{{1}} spent, {{R}} added"
    );
    assert_eq!(s.characteristics(maw).unwrap().colors, vec![Color::Red]);
    assert!(
        activate_for_mana(&s, P0, maw, 1, Payment::from_pool(), ManaType::Blue).is_err(),
        "only once each turn"
    );
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(s.characteristics(maw).unwrap().colors.is_empty());
}

/// A test creature card of the given subtypes.
fn creature(name: &str, cost: &str, subtypes: &[&str]) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        cost,
        subtypes,
        1,
        1,
    )
}

/// Casts `card` from hand, pays with `lands`, resolves it and answers its
/// "as this enters, choose a creature type" with `choice`.
fn cast_choosing(s: &GameState, card: &OracleId, lands: &[ObjectId], choice: &str) -> GameState {
    let s = resolve_top(&cast(s, P0, card, vec![], Payment::tap(lands)));
    enter_choice_for(&s, card);
    name(&s, P0, choice)
}

/// Chronicle of Victory: "As Chronicle of Victory enters, choose a creature
/// type. Creatures you control of the chosen type get +2/+2 and have first
/// strike and trample. Whenever you cast a spell of the chosen type, draw a
/// card."
#[test]
fn chronicle_of_victory_pumps_and_draws_for_the_chosen_type() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 9])
        .battlefield(P0, &[BEAR_CUB])
        .permanent(P0, creature("Goblin Guide", "{R}", &["Goblin"]))
        .hand(P0, &[CHRONICLE_OF_VICTORY, BEAR_CUB])
        .card_in_hand(P0, creature("Goblin Two", "{1}", &["Goblin"]))
        .library(P0, &[PLAINS, PLAINS])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = cast_choosing(&s, &CHRONICLE_OF_VICTORY, &forests[..6], "Goblin");
    let goblin = s.find_on_battlefield_named(P0, "Goblin Guide").unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((s.power(goblin), s.toughness(goblin)), (Some(3), Some(3)));
    assert!(s.has_keyword(goblin, Keyword::FirstStrike));
    assert!(s.has_keyword(goblin, Keyword::Trample));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(2), Some(2)));
    assert!(!s.has_keyword(bear, Keyword::Trample));
    // A Goblin spell draws a card; a Bear spell doesn't.
    let hand = s.player(P0).hand.len();
    let two = s.find_in_hand_named(P0, "Goblin Two").unwrap();
    let cast_goblin = cast_from(&s, P0, two, vec![], Payment::tap(&forests[6..7])).unwrap();
    assert_eq!(cast_goblin.stack.len(), 2, "the draw trigger");
    let drawn = resolve_top(&cast_goblin);
    assert_eq!(drawn.player(P0).hand.len(), hand);
    let cast_bear = cast(&s, P0, &BEAR_CUB, vec![], Payment::tap(&forests[7..9]));
    assert_eq!(cast_bear.stack.len(), 1, "no trigger");
}

/// Dawn-Blessed Pennant: "As this artifact enters, choose Elemental, Elf,
/// Faerie, Giant, Goblin, Kithkin, Merfolk, or Treefolk. Whenever a
/// permanent you control of the chosen type enters, you gain 1 life. {2},
/// {T}, Sacrifice this artifact: Return target card of the chosen type from
/// your graveyard to your hand."
#[test]
fn dawn_blessed_pennant_gains_life_and_returns_a_card_of_the_chosen_type() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 6])
        .hand(P0, &[DAWN_BLESSED_PENNANT, BEAR_CUB])
        .card_in_hand(P0, creature("Goblin One", "{1}", &["Goblin"]))
        .card_in_graveyard(P0, creature("Goblin Dead", "{1}", &["Goblin"]))
        .graveyard(P0, &[BEAR_CUB])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let entered = resolve_top(&cast(
        &s,
        P0,
        &DAWN_BLESSED_PENNANT,
        vec![],
        Payment::tap(&forests[..1]),
    ));
    assert!(
        apply(
            &entered,
            GameAction::ChooseName {
                player: P0,
                name: "Bear".into()
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "not one of the eight"
    );
    let s = name(&entered, P0, "Goblin");
    let pennant = s.find_on_battlefield(P0, &DAWN_BLESSED_PENNANT).unwrap();
    // A Goblin entering gains 1 life; a Bear doesn't.
    let one = s.find_in_hand_named(P0, "Goblin One").unwrap();
    let g = resolve_top(&cast_from(&s, P0, one, vec![], Payment::tap(&forests[1..2])).unwrap());
    assert_eq!(g.stack.len(), 1, "the life trigger");
    assert_eq!(resolve_top(&g).player(P0).life, 21);
    let b = resolve_top(&cast(
        &s,
        P0,
        &BEAR_CUB,
        vec![],
        Payment::tap(&forests[1..3]),
    ));
    assert!(b.stack.is_empty());
    assert_eq!(b.player(P0).life, 20);
    // The sacrifice ability returns a Goblin card, not a Bear card.
    let dead = s.find_in_graveyard_named(P0, "Goblin Dead").unwrap();
    let bear_card = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let sac = ability_index(&s, pennant, "Sacrifice this artifact");
    assert!(
        activate(
            &s,
            P0,
            pennant,
            sac,
            vec![Target::Object(bear_card)],
            Payment::tap(&forests[3..5])
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            pennant,
            sac,
            vec![Target::Object(dead)],
            Payment::tap(&forests[3..5]),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand_named(P0, "Goblin Dead").is_some());
    assert!(s.find_in_graveyard(P0, &DAWN_BLESSED_PENNANT).is_some());
}

/// Firdoch Core: "Changeling"; "{T}: Add one mana of any color."; "{4}: This
/// artifact becomes a 4/4 artifact creature until end of turn."
#[test]
fn firdoch_core_taps_for_any_color_and_becomes_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[FIRDOCH_CORE])
        .battlefield(P0, &[FOREST; 4])
        .build();
    let core = s.find_on_battlefield(P0, &FIRDOCH_CORE).unwrap();
    assert!(s.has_keyword(core, Keyword::Changeling));
    assert!(!s.is_creature(core));
    assert_eq!(
        s.mana_choices(core, ability_index_of_mana(&s, core)).len(),
        5
    );
    let tapped = activate_for_mana(
        &s,
        P0,
        core,
        ability_index_of_mana(&s, core),
        Payment::default(),
        ManaType::Black,
    )
    .unwrap();
    assert_eq!(tapped.player(P0).mana_pool.total(), 1);
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let animate = ability_index(&s, core, "4/4");
    let s = resolve_top(&activate(&s, P0, core, animate, vec![], Payment::tap(&forests)).unwrap());
    assert!(s.is_creature(core));
    let chars = s.characteristics(core).unwrap();
    assert!(chars.types.contains(&CardType::Artifact));
    assert!(chars.types.contains(&CardType::Kindred));
    assert!(chars.has_subtype("Goblin"), "changeling");
    assert_eq!((s.power(core), s.toughness(core)), (Some(4), Some(4)));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(!s.is_creature(core));
}

/// The index of the first mana ability of `source`.
fn ability_index_of_mana(s: &GameState, source: ObjectId) -> usize {
    s.abilities_of(source)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap()
}
/// Gathering Stone: "Spells you cast of the chosen type cost {1} less to
/// cast"; entering, it looks at the top card: a card of the chosen type
/// may be revealed and put into hand; declined, it may be put into the
/// graveyard; both declined, it stays on top.
#[test]
fn gathering_stone_takes_a_top_card_of_the_chosen_type() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 4])
        .hand(P0, &[GATHERING_STONE])
        .card_in_hand(P0, creature("Goblin One", "{1}", &["Goblin"]))
        .library(P0, &[TARFIRE, PLAINS])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(&cast_choosing(&s, &GATHERING_STONE, &forests, "Goblin"));
    let tarfire = s.player(P0).library[0];
    let taken = choose(&s, P0, vec![tarfire]);
    assert!(
        taken.find_in_hand(P0, &TARFIRE).is_some(),
        "a Kindred Goblin card"
    );
    assert!(taken.pending.is_none(), "nothing more to look at");
    let declined = choose(&s, P0, vec![]);
    let binned = choose(&declined, P0, vec![tarfire]);
    assert!(binned.find_in_graveyard(P0, &TARFIRE).is_some());
    let kept = choose(&declined, P0, vec![]);
    assert_eq!(kept.player(P0).library[0], tarfire);
    // The Goblin costs {1} less: free.
    let one = taken.find_in_hand_named(P0, "Goblin One").unwrap();
    let s = resolve_top(
        &cast_from(&taken, P0, one, vec![], Payment::default()).unwrap_or_else(|e| panic!("{e}")),
    );
    assert!(s.find_on_battlefield_named(P0, "Goblin One").is_some());
}

/// Gathering Stone: a top card not of the chosen type is only offered for
/// the graveyard; at the beginning of your upkeep it looks again.
#[test]
fn gathering_stone_looks_again_at_the_beginning_of_your_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 4])
        .hand(P0, &[GATHERING_STONE])
        .library(P0, &[PLAINS, TARFIRE, PLAINS])
        .library(P1, &[PLAINS, PLAINS])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(&cast_choosing(&s, &GATHERING_STONE, &forests, "Goblin"));
    let plains = s.player(P0).library[0];
    assert!(matches!(
        &s.pending,
        Some(Decision::EffectChoice { choice: EffectChoice::ChooseCards { candidates, .. }, .. })
            if candidates == &vec![plains]
    ));
    let s = choose(&s, P0, vec![plains]);
    assert!(s.find_in_graveyard(P0, &PLAINS).is_some());
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let tarfire = s.player(P0).library[0];
    let s = choose(&s, P0, vec![tarfire]);
    assert!(s.find_in_hand(P0, &TARFIRE).is_some());
}

/// Puca's Eye: "When this artifact enters, draw a card, then choose a
/// color. This artifact becomes the chosen color. {3}, {T}: Draw a card.
/// Activate only if there are five colors among permanents you control."
#[test]
fn pucas_eye_becomes_a_color_and_draws_with_five_colors() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 5])
        .permanent(P0, creature("White One", "{W}", &["Soldier"]))
        .permanent(P0, creature("Blue One", "{U}", &["Merfolk"]))
        .permanent(P0, creature("Black One", "{B}", &["Zombie"]))
        .hand(P0, &[PUCAS_EYE])
        .library(P0, &[PLAINS, PLAINS, PLAINS])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &PUCAS_EYE,
        vec![],
        Payment::tap(&forests[..2]),
    )));
    assert_eq!(s.player(P0).hand.len(), 1, "drew a card");
    let s = option(&s, P0, GREEN);
    let eye = s.find_on_battlefield(P0, &PUCAS_EYE).unwrap();
    assert_eq!(s.characteristics(eye).unwrap().colors, vec![Color::Green]);
    // White, blue, black and green: four colors.
    let draw = ability_index(&s, eye, "{3}, {T}");
    assert!(activate(&s, P0, eye, draw, vec![], Payment::tap(&forests[2..5])).is_err());
    let s = Scenario::new()
        .permanent(P0, creature("Red One", "{R}", &["Goblin"]))
        .add_to(&s);
    let s =
        resolve_top(&activate(&s, P0, eye, draw, vec![], Payment::tap(&forests[2..5])).unwrap());
    assert_eq!(s.player(P0).hand.len(), 2);
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(
        s.characteristics(eye).unwrap().colors,
        vec![Color::Green],
        "for as long as it's on the battlefield"
    );
}

/// Springleaf Drum: "{T}, Tap an untapped creature you control: Add one
/// mana of any color." (a summoning-sick creature may pay it, rule 302.6
/// only covers {T} costs of the creature's own abilities).
#[test]
fn springleaf_drum_taps_a_creature_for_any_color() {
    let s = Scenario::new()
        .battlefield(P0, &[SPRINGLEAF_DRUM, BEAR_CUB])
        .build();
    let drum = s.find_on_battlefield(P0, &SPRINGLEAF_DRUM).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.mana_choices(drum, 0).len(), 5);
    assert!(activate_for_mana(&s, P0, drum, 0, Payment::default(), ManaType::Blue).is_err());
    let tap_bear = Payment {
        additional: vec![AdditionalCost::Tap(vec![bear])],
        ..Payment::default()
    };
    let s = activate_for_mana(&s, P0, drum, 0, tap_bear, ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 1);
    assert!(s.object(bear).unwrap().tapped);
    assert!(s.object(drum).unwrap().tapped);
}

/// Stalactite Dagger: "When this Equipment enters, create a 1/1 colorless
/// Shapeshifter creature token with changeling. Equipped creature gets
/// +1/+1 and is all creature types. Equip {2}"
#[test]
fn stalactite_dagger_makes_a_shapeshifter_and_equips() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P0, &[FOREST; 4])
        .hand(P0, &[STALACTITE_DAGGER])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &STALACTITE_DAGGER,
        vec![],
        Payment::tap(&forests[..2]),
    )));
    let token = s
        .permanents()
        .find(|o| o.card.is_token && o.card.name == "Shapeshifter Token")
        .map(|o| o.id)
        .expect("a Shapeshifter token");
    assert!(s.has_keyword(token, Keyword::Changeling));
    assert_eq!((s.power(token), s.toughness(token)), (Some(1), Some(1)));
    let dagger = s.find_on_battlefield(P0, &STALACTITE_DAGGER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let equip = s
        .abilities_of(dagger)
        .iter()
        .position(|a| matches!(a, Ability::Equip(_)))
        .unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            dagger,
            equip,
            vec![Target::Object(bear)],
            Payment::tap(&forests[2..4]),
        )
        .unwrap(),
    );
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
    let chars = s.characteristics(bear).unwrap();
    assert!(chars.has_subtype("Bear"));
    assert!(chars.has_subtype("Merfolk"));
}
