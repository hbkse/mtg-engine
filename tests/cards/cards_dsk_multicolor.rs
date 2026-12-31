//! Behaviour tests for the multicolor Duskmourn: House of Horror (DSK)
//! cards: each test casts, activates, triggers or attacks with the card and
//! checks the result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn insects(s: &GameState) -> usize {
    s.battlefield
        .iter()
        .filter(|id| s.object(**id).unwrap().card.name == "Insect Token")
        .count()
}

/// Broodspinner: "{4}{B}{G}, {T}, Sacrifice this creature: Create a number
/// of 1/1 black and green Insect creature tokens with flying equal to the
/// number of card types among cards in your graveyard." The sacrificed
/// creature is counted (it is paid as a cost): creature, land and instant.
#[test]
fn broodspinner_makes_an_insect_per_card_type_in_your_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[BROODSPINNER])
        .graveyard(P0, &[FOREST, LIGHTNING_BOLT, FOREST])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 5)
        .build();
    let b = s.find_on_battlefield(P0, &BROODSPINNER).unwrap();
    let i = ability_index(&s, b, "Create a number of");
    let s = resolve_top(&activate(&s, P0, b, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(insects(&s), 3);
    let token = s
        .battlefield
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Insect Token")
        .unwrap();
    assert!(s.has_keyword(token, Keyword::Flying));
    assert_eq!((s.power(token), s.toughness(token)), (Some(1), Some(1)));
}

/// With only the sacrificed creature in the graveyard: one Insect.
#[test]
fn broodspinner_counts_itself() {
    let s = Scenario::new()
        .battlefield(P0, &[BROODSPINNER])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 5)
        .build();
    let b = s.find_on_battlefield(P0, &BROODSPINNER).unwrap();
    let i = ability_index(&s, b, "Create a number of");
    let s = resolve_top(&activate(&s, P0, b, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(insects(&s), 1);
}

/// Oblivious Bookworm at P0's end step after `before` (applied to the
/// position with its library of Bolt and Islands), drawing: returns the
/// state after the draw.
fn bookworm_draws(manifest_first: bool) -> GameState {
    let manifest = CardDefinition::sorcery(OracleId::new("test-manifest"), "Test Manifest", "{0}")
        .spell(vec![], Effect::manifest_top(1));
    let s = Scenario::new()
        .battlefield(P0, &[OBLIVIOUS_BOOKWORM])
        .card_in_hand(P0, manifest)
        .library(P0, &[ISLAND, LIGHTNING_BOLT, ISLAND])
        .build();
    let s = if manifest_first {
        let card = s.find_in_hand_named(P0, "Test Manifest").unwrap();
        let s = cast_from(&s, P0, card, vec![], Payment::default()).unwrap();
        resolve_top(&s)
    } else {
        s
    };
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    option(&s, P0, 1)
}

/// Oblivious Bookworm: "At the beginning of your end step, you may draw a
/// card. If you do, discard a card unless ..." — nothing entered face down
/// and nothing was turned face up: discard.
#[test]
fn oblivious_bookworm_draws_then_discards() {
    let s = bookworm_draws(false);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::Discard { .. },
        ..
    }) = &s.pending
    else {
        panic!("expected the discard, got {:?}", s.pending);
    };
    let hand = s.player(P0).hand.clone();
    assert_eq!(hand.len(), 2, "the manifest sorcery and the card drawn");
    let s = choose(&s, P0, vec![hand[0]]);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Oblivious Bookworm: "... unless a permanent entered the battlefield face
/// down under your control this turn": no discard.
#[test]
fn oblivious_bookworm_keeps_the_card_after_a_face_down_permanent_entered() {
    let s = bookworm_draws(true);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).hand.len(), 1, "the card drawn");
}

/// Oblivious Bookworm: a permanent "entered the battlefield face down under
/// your control" by who controlled it as it entered (rule 110.2): one given
/// away afterwards still counts.
#[test]
fn oblivious_bookworm_counts_a_face_down_permanent_that_entered_under_your_control() {
    let manifest = CardDefinition::sorcery(OracleId::new("test-manifest"), "Test Manifest", "{0}")
        .spell(vec![], Effect::manifest_top(1));
    let s = Scenario::new()
        .battlefield(P0, &[OBLIVIOUS_BOOKWORM])
        .card_in_hand(P0, manifest)
        .hand(P0, &[HARMLESS_OFFERING])
        .library(P0, &[ISLAND, LIGHTNING_BOLT, ISLAND])
        .mana(P0, ManaType::Red, 3)
        .build();
    let card = s.find_in_hand_named(P0, "Test Manifest").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let face_down = *s.battlefield.last().unwrap();
    let s = give_away(&s, P0, face_down);
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = option(&resolve_top(&s), P0, 1);
    assert!(s.pending.is_none(), "no discard");
    assert_eq!(s.player(P0).hand.len(), 1, "the card drawn");
}

/// Oblivious Bookworm: "unless a permanent entered the battlefield face
/// down under your control this turn or you turned a permanent face up this
/// turn": a permanent that entered face down and was turned face up since
/// still entered face down (and was turned face up).
#[test]
fn oblivious_bookworm_keeps_the_card_after_turning_a_permanent_face_up() {
    let manifest = CardDefinition::sorcery(OracleId::new("test-manifest"), "Test Manifest", "{0}")
        .spell(vec![], Effect::manifest_top(1));
    let s = Scenario::new()
        .battlefield(P0, &[OBLIVIOUS_BOOKWORM, FOREST, FOREST])
        .card_in_hand(P0, manifest)
        .library(P0, &[BEAR_CUB, LIGHTNING_BOLT, ISLAND])
        .build();
    let card = s.find_in_hand_named(P0, "Test Manifest").unwrap();
    let s = cast_from(&s, P0, card, vec![], Payment::default()).unwrap();
    let s = resolve_top(&s);
    let bear = *s.battlefield.last().unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = apply(
        &s,
        GameAction::turn_face_up(P0, bear)
            .payment(Payment::tap(&forests))
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Winter, Misanthropic Guide: "Delirium — As long as there are four or
/// more card types among cards in your graveyard, each opponent's maximum
/// hand size is equal to seven minus the number of those card types."
#[test]
fn winter_shrinks_opponents_hands_with_delirium() {
    let s = Scenario::new()
        .battlefield(P0, &[WINTER_MISANTHROPIC_GUIDE])
        .graveyard(P0, &[FOREST, BEAR_CUB, LIGHTNING_BOLT])
        .build();
    assert_eq!(s.max_hand_size(P1), Some(7), "three types: no delirium");
    let s = Scenario::new()
        .battlefield(P0, &[WINTER_MISANTHROPIC_GUIDE])
        .graveyard(P0, &[FOREST, BEAR_CUB, LIGHTNING_BOLT, SOL_RING])
        .build();
    assert_eq!(s.max_hand_size(P1), Some(3));
    assert_eq!(s.max_hand_size(P0), Some(7));
}

/// Winter: "At the beginning of your upkeep, each player draws two cards."
#[test]
fn winter_makes_each_player_draw_two_in_your_upkeep() {
    let s = Scenario::new()
        .step(Step::Untap)
        .battlefield(P0, &[WINTER_MISANTHROPIC_GUIDE])
        .library(P0, &[FOREST, FOREST, FOREST])
        .library(P1, &[ISLAND, ISLAND, ISLAND])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P1).hand.len(), 2);
}

/// Niko, Light of Hope: "When Niko enters, create two Shard tokens."
#[test]
fn niko_makes_two_shards_as_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[NIKO_LIGHT_OF_HOPE])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = cast(&s, P0, &NIKO_LIGHT_OF_HOPE, vec![], Payment::from_pool());
    let s = resolve_top(&resolve_top(&s));
    let shards: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Shard Token")
        .collect();
    assert_eq!(shards.len(), 2);
    assert!(
        s.characteristics(shards[0])
            .unwrap()
            .has_type(CardType::Enchantment)
    );
}

/// Niko: "{2}, {T}: Exile target nonlegendary creature you control. Shards
/// you control become copies of it until the next end step. Return it to
/// the battlefield under its owner's control at the beginning of the next
/// end step."
#[test]
fn niko_turns_shards_into_copies_until_the_next_end_step() {
    let shard = || mtg_engine::cards::token(&mtg_engine::cards::token_ids::SHARD).unwrap();
    let s = Scenario::new()
        .battlefield(P0, &[NIKO_LIGHT_OF_HOPE, SERRA_ANGEL, ISLAND, ISLAND])
        .permanent(P0, shard())
        .permanent(P0, shard())
        .build();
    let niko = s.find_on_battlefield(P0, &NIKO_LIGHT_OF_HOPE).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let index = ability_index(&s, niko, "Exile target nonlegendary creature");
    assert!(
        activate(
            &s,
            P0,
            niko,
            index,
            vec![Target::Object(niko)],
            Payment::tap(&islands)
        )
        .is_err(),
        "Niko is legendary"
    );
    let s = activate(
        &s,
        P0,
        niko,
        index,
        vec![Target::Object(angel)],
        Payment::tap(&islands),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.object(angel).is_none(), "exiled");
    let shards: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.is_token)
        .collect();
    assert_eq!(shards.len(), 2);
    for id in &shards {
        let c = s.characteristics(*id).unwrap();
        assert_eq!(c.name, "Serra Angel");
        assert_eq!((s.power(*id), s.toughness(*id)), (Some(4), Some(4)));
        assert!(s.has_keyword(*id, Keyword::Flying));
    }
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    for id in &shards {
        assert_eq!(
            s.characteristics(*id).unwrap().name,
            "Shard Token",
            "no longer copies"
        );
    }
    let s = resolve_top(&s);
    assert!(
        s.permanents()
            .any(|o| !o.card.is_token && o.card.oracle_id == Some(SERRA_ANGEL)),
        "returned"
    );
}

/// Zimone with `lands` Forests on the battlefield and a Forest in hand
/// (played when `play` is set), at its end step trigger (if any).
fn zimone_at_end_step(lands: usize, play: bool) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[ZIMONE_ALL_QUESTIONING])
        .battlefield(P0, &vec![FOREST; lands])
        .hand(P0, &[FOREST])
        .build();
    let s = if play { play_land(&s, P0, &FOREST) } else { s };
    advance_until(&s, |s| s.turn.step == Step::End)
}

fn primo(s: &GameState) -> Option<ObjectId> {
    s.battlefield
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Primo, the Indivisible")
}

/// Zimone, All-Questioning: "At the beginning of your end step, if a land
/// entered the battlefield under your control this turn and you control a
/// prime number of lands, create Primo, the Indivisible ... then put that
/// many +1/+1 counters on it." Four lands plus the one played: five.
#[test]
fn zimone_creates_primo_with_a_prime_number_of_lands() {
    let s = zimone_at_end_step(4, true);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let primo = primo(&s).expect("Primo");
    assert_eq!((s.power(primo), s.toughness(primo)), (Some(5), Some(5)));
    assert!(s.characteristics(primo).unwrap().is_legendary());
}

/// Zimone: six lands isn't prime; five lands without one entering this
/// turn doesn't trigger either.
#[test]
fn zimone_needs_a_prime_number_and_a_land_entering() {
    let s = zimone_at_end_step(5, true);
    assert!(s.stack.is_empty(), "six lands");
    let s = zimone_at_end_step(5, false);
    assert!(s.stack.is_empty(), "no land entered");
    let s = zimone_at_end_step(1, true);
    assert_eq!(s.stack.len(), 1, "two lands: prime");
}

/// Zimone: a land "entered the battlefield under your control" by who
/// controlled it as it entered (rule 110.2): one given away afterwards still
/// counts (and no longer counts among the lands you control: three).
#[test]
fn zimone_counts_a_land_that_entered_under_your_control() {
    let s = Scenario::new()
        .battlefield(P0, &[ZIMONE_ALL_QUESTIONING, FOREST, FOREST, FOREST])
        .hand(P0, &[FOREST, HARMLESS_OFFERING])
        .mana(P0, ManaType::Red, 3)
        .build();
    let before: Vec<ObjectId> = s.find_all_on_battlefield(P0, &FOREST);
    let s = play_land(&s, P0, &FOREST);
    let played = s
        .find_all_on_battlefield(P0, &FOREST)
        .into_iter()
        .find(|id| !before.contains(id))
        .unwrap();
    let s = give_away(&s, P0, played);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let primo = primo(&s).expect("Primo");
    assert_eq!(s.power(primo), Some(3));
}

/// The Jolly Balloon Man: "{1}, {T}: Create a token that's a copy of
/// The Jolly Balloon Man: with Doubling Season, both Balloons are
/// sacrificed at the end step (rule 603.7c).
#[test]
fn the_jolly_balloon_man_sacrifices_every_balloon_a_doubler_made() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[THE_JOLLY_BALLOON_MAN, BEAR_CUB, MOUNTAIN, DOUBLING_SEASON],
        )
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let man = s.find_on_battlefield(P0, &THE_JOLLY_BALLOON_MAN).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let index = ability_index(&s, man, "Create a token that's a copy");
    let s = activate(
        &s,
        P0,
        man,
        index,
        vec![Target::Object(bear)],
        Payment::tap(&[mountain]),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.find_all_on_battlefield(P0, &BEAR_CUB).len(), 3);
    let s = through_end_step(&s);
    assert_eq!(s.find_all_on_battlefield(P0, &BEAR_CUB), vec![bear]);
}

/// another target creature you control, except it's a 1/1 red Balloon
/// creature in addition to its other colors and types and it has flying and
/// haste. Sacrifice it at the beginning of the next end step."
#[test]
fn the_jolly_balloon_man_makes_a_short_lived_balloon_copy() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_JOLLY_BALLOON_MAN, BEAR_CUB, MOUNTAIN])
        .build();
    let man = s.find_on_battlefield(P0, &THE_JOLLY_BALLOON_MAN).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let index = ability_index(&s, man, "Create a token that's a copy");
    assert!(
        activate(
            &s,
            P0,
            man,
            index,
            vec![Target::Object(man)],
            Payment::tap(&[mountain])
        )
        .is_err(),
        "another creature"
    );
    let s = activate(
        &s,
        P0,
        man,
        index,
        vec![Target::Object(bear)],
        Payment::tap(&[mountain]),
    )
    .unwrap();
    let s = resolve_top(&s);
    let token = *s.battlefield.last().unwrap();
    let c = s.characteristics(token).unwrap();
    assert_eq!(c.name, "Bear Cub");
    assert!(c.colors.contains(&Color::Red) && c.colors.contains(&Color::Green));
    assert!(c.has_subtype("Bear") && c.has_subtype("Balloon"));
    assert_eq!((s.power(token), s.toughness(token)), (Some(1), Some(1)));
    assert!(s.has_keyword(token, Keyword::Flying) && s.has_keyword(token, Keyword::Haste));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(s.object(token).is_none(), "sacrificed");
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// Smoky Lounge: "At the beginning of your first main phase, add {R}{R}.
/// Spend this mana only to cast Room spells and unlock doors." The mana
/// pays the {3}{U} unlock cost of Misty Salon (rules 106.6, 116.2m), not a
/// creature spell; Misty Salon's "When you unlock this door, create an X/X
/// blue Spirit creature token with flying, where X is the number of
/// unlocked doors among Rooms you control" then makes a 2/2.
#[test]
fn smoky_lounge_mana_unlocks_misty_salon() {
    let s = Scenario::new()
        .step(Step::Upkeep)
        .battlefield(P0, &[SMOKY_LOUNGE_MISTY_SALON])
        .unlocked(P0, &SMOKY_LOUNGE_MISTY_SALON, &[SplitHalf::Left])
        .hand(P0, &[BEAR_CUB])
        .library(P0, &[FOREST, FOREST])
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.turn.step, Step::PrecombatMain);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 2);
    // Bear Cub's {1}{G}: the restricted {R}{R} can't pay its generic part.
    let s = Scenario::new().mana(P0, ManaType::Green, 1).add_to(&s);
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    assert!(cast_from(&s, P0, bear, vec![], Payment::from_pool()).is_err());
    // {3}{U}: {R}{R}, {G} and {U}.
    let s = Scenario::new().mana(P0, ManaType::Blue, 1).add_to(&s);
    let room = s
        .find_on_battlefield(P0, &SMOKY_LOUNGE_MISTY_SALON)
        .unwrap();
    let s = unlock_door(&s, P0, room, SplitHalf::Right);
    assert!(s.player(P0).mana_pool.is_empty());
    let s = resolve_top(&s);
    let spirit = *s.battlefield.last().unwrap();
    assert_eq!(s.characteristics(spirit).unwrap().name, "Spirit Token");
    assert_eq!((s.power(spirit), s.toughness(spirit)), (Some(2), Some(2)));
    assert!(s.has_keyword(spirit, Keyword::Flying));
}

/// Smoky Lounge's mana casts a Room spell (either half).
#[test]
fn smoky_lounge_mana_casts_room_spells() {
    let s = Scenario::new()
        .step(Step::Upkeep)
        .battlefield(P0, &[SMOKY_LOUNGE_MISTY_SALON])
        .unlocked(P0, &SMOKY_LOUNGE_MISTY_SALON, &[SplitHalf::Left])
        .hand(P0, &[SURGICAL_SUITE_HOSPITAL_ROOM])
        .library(P0, &[FOREST, FOREST])
        .build();
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    let s = Scenario::new().mana(P0, ManaType::White, 1).add_to(&s);
    // Surgical Suite: {1}{W} from {R} and {W}.
    let s = cast_room_half(
        &s,
        P0,
        &SURGICAL_SUITE_HOSPITAL_ROOM,
        SplitHalf::Left,
        vec![],
        Payment::from_pool(),
    );
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
}

/// Inquisitive Glimmer: "Enchantment spells you cast cost {1} less to
/// cast. Unlock costs you pay cost {1} less." Hospital Room's {3}{W} unlock
/// cost is {2}{W} (rule 118.7a); an opponent's unlock costs aren't
/// reduced.
#[test]
fn inquisitive_glimmer_reduces_unlock_costs() {
    let s = Scenario::new()
        .battlefield(P0, &[INQUISITIVE_GLIMMER, SURGICAL_SUITE_HOSPITAL_ROOM])
        .unlocked(P0, &SURGICAL_SUITE_HOSPITAL_ROOM, &[SplitHalf::Left])
        .mana(P0, ManaType::White, 3)
        .build();
    let room = s
        .find_on_battlefield(P0, &SURGICAL_SUITE_HOSPITAL_ROOM)
        .unwrap();
    let s = unlock_door(&s, P0, room, SplitHalf::Right);
    assert!(s.player(P0).mana_pool.is_empty());
    assert_eq!(s.object(room).unwrap().unlocked, SplitHalf::BOTH.to_vec());
    let theirs = Scenario::new()
        .battlefield(P0, &[INQUISITIVE_GLIMMER])
        .battlefield(P1, &[SURGICAL_SUITE_HOSPITAL_ROOM])
        .build();
    let their_room = theirs
        .find_on_battlefield(P1, &SURGICAL_SUITE_HOSPITAL_ROOM)
        .unwrap();
    assert_eq!(
        mtg_engine::mechanics::room::unlock_cost(&theirs, P1, their_room, SplitHalf::Right)
            .unwrap()
            .to_string(),
        "{3}{W}"
    );
}

/// Inquisitive Glimmer's other ability: a Room spell is an enchantment
/// spell, so casting Surgical Suite costs {W}.
#[test]
fn inquisitive_glimmer_reduces_room_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[INQUISITIVE_GLIMMER])
        .hand(P0, &[SURGICAL_SUITE_HOSPITAL_ROOM])
        .mana(P0, ManaType::White, 1)
        .build();
    let s = cast_room_half(
        &s,
        P0,
        &SURGICAL_SUITE_HOSPITAL_ROOM,
        SplitHalf::Left,
        vec![],
        Payment::from_pool(),
    );
    assert!(s.player(P0).mana_pool.is_empty());
}

/// Marina Vendrell: "{T}: Lock or unlock a door of target Room you
/// control. Activate only as a sorcery." With Surgical Suite unlocked, she
/// may lock it or unlock Hospital Room (rules 709.5f-g); locking turns its
/// ability off, and unlocking it again triggers it again (709.5h).
#[test]
fn marina_vendrell_locks_and_unlocks_doors() {
    let s = Scenario::new()
        .battlefield(P0, &[MARINA_VENDRELL, SURGICAL_SUITE_HOSPITAL_ROOM])
        .unlocked(P0, &SURGICAL_SUITE_HOSPITAL_ROOM, &[SplitHalf::Left])
        .build();
    let marina = s.find_on_battlefield(P0, &MARINA_VENDRELL).unwrap();
    let room = s
        .find_on_battlefield(P0, &SURGICAL_SUITE_HOSPITAL_ROOM)
        .unwrap();
    let i = ability_index(&s, marina, "Lock or unlock");
    let s = activate(
        &s,
        P0,
        marina,
        i,
        vec![Target::Object(room)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    // 0: lock Surgical Suite; 1: unlock Hospital Room.
    let s = option(&s, P0, 0);
    assert!(s.object(room).unwrap().unlocked.is_empty());
    assert!(!s.characteristics(room).unwrap().is_named());
    // Sorcery speed, and only a Room you control.
    assert!(s.stack.is_empty());
}

/// Marina Vendrell: "When Marina Vendrell enters, reveal the top seven
/// cards of your library. Put all enchantment cards from among them into
/// your hand and the rest on the bottom of your library in a random
/// order."
#[test]
fn marina_vendrell_takes_the_enchantments_from_the_top_seven() {
    let s = Scenario::new()
        .hand(P0, &[MARINA_VENDRELL])
        .library(
            P0,
            &[
                SURGICAL_SUITE_HOSPITAL_ROOM,
                ISLAND,
                SMOKY_LOUNGE_MISTY_SALON,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                BEAR_CUB,
            ],
        )
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MARINA_VENDRELL,
        vec![],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| s.stack.is_empty() && s.pending.is_none());
    assert!(s.find_in_hand(P0, &SURGICAL_SUITE_HOSPITAL_ROOM).is_some());
    assert!(s.find_in_hand(P0, &SMOKY_LOUNGE_MISTY_SALON).is_some());
    assert_eq!(s.player(P0).hand.len(), 2);
    // Bear Cub was eighth: now on top, the five Islands below it.
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.oracle_id, Some(BEAR_CUB));
    assert_eq!(s.player(P0).library.len(), 6);
}

/// Answers a pending trigger-target decision, first checking that each of
/// `illegal` is refused.
fn pick_trigger_target(s: &GameState, legal: Target, illegal: &[Target]) -> GameState {
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { .. })),
        "expected trigger targets, got {:?}",
        s.pending
    );
    for bad in illegal {
        assert!(
            apply(
                s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![*bad]
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "{bad:?} isn't a legal target"
        );
    }
    choose_targets(s, P0, vec![legal])
}

/// A zero-cost enchantment, to make an enchantment enter under P0's control.
fn test_enchantment() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-enchantment"), "Test Enchantment", "{0}")
}

/// Casts the test enchantment from P0's hand and resolves it, leaving the
/// eerie triggers (if any) on the stack.
fn cast_test_enchantment(s: &GameState) -> GameState {
    let card = s.find_in_hand_named(P0, "Test Enchantment").unwrap();
    resolve_top(&cast_from(s, P0, card, vec![], Payment::default()).unwrap())
}

/// Arabella, Abandoned Doll: "Whenever Arabella attacks, it deals X damage
/// to each opponent and you gain X life, where X is the number of creatures
/// you control with power 2 or less." Arabella (1) and Bear Cub (2) count,
/// Siege Wurm (5) doesn't.
#[test]
fn arabella_drains_for_each_small_creature_you_control() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ARABELLA_ABANDONED_DOLL, BEAR_CUB, SIEGE_WURM])
        .build();
    let arabella = s.find_on_battlefield(P0, &ARABELLA_ABANDONED_DOLL).unwrap();
    let s = attack(&s, P0, &[arabella], P1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 22);
}

/// Baseball Bat: "When this Equipment enters, attach it to target creature
/// you control. Equipped creature gets +1/+1." An opponent's creature isn't
/// a legal target.
#[test]
fn baseball_bat_attaches_to_a_creature_you_control_as_it_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[BASEBALL_BAT])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(&s, P0, &BASEBALL_BAT, vec![], Payment::from_pool()));
    let s = pick_trigger_target(&s, Target::Object(bear), &[Target::Object(theirs)]);
    let s = resolve_top(&s);
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
}

/// Baseball Bat: "Whenever equipped creature attacks, tap up to one target
/// creature." Tapping a creature, and choosing no target.
#[test]
fn baseball_bat_taps_a_creature_when_the_equipped_creature_attacks() {
    let build = || {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .attached(P0, &BASEBALL_BAT, P0, &BEAR_CUB)
            .build()
    };
    let s = build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let attacked = attack(&s, P0, &[bear], P1);
    let tapped = resolve_top(&pick_trigger_target(&attacked, Target::Object(theirs), &[]));
    assert!(tapped.object(theirs).unwrap().tapped);

    let attacked = attack(&build(), P0, &[bear], P1);
    let none = resolve_top(&pick_trigger_target(&attacked, Target::Unchosen, &[]));
    assert!(!none.object(theirs).unwrap().tapped);
}

/// A graveyard with four card types (land, creature, instant, artifact).
const DELIRIUM_YARD: [OracleId; 4] = [FOREST, BEAR_CUB, LIGHTNING_BOLT, SOL_RING];

/// Beastie Beatdown: "Choose target creature you control and target
/// creature an opponent controls. Delirium — If there are four or more card
/// types among cards in your graveyard, put two +1/+1 counters on the
/// creature you control. The creature you control deals damage equal to its
/// power to the creature an opponent controls." Without delirium: 2 damage
/// kills Grizzly Bears; your own creature isn't a legal second target.
#[test]
fn beastie_beatdown_without_delirium_deals_damage_equal_to_power() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[BEASTIE_BEATDOWN])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &BEASTIE_BEATDOWN,
            vec![Target::Object(bear), Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &BEASTIE_BEATDOWN,
        vec![Target::Object(bear), Target::Object(theirs)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(
        s.object(bear)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0
    );
}

/// Beastie Beatdown with delirium: two +1/+1 counters first, so the
/// creature deals 4.
#[test]
fn beastie_beatdown_with_delirium_adds_counters_before_dealing_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SIEGE_WURM])
        .graveyard(P0, &DELIRIUM_YARD)
        .hand(P0, &[BEASTIE_BEATDOWN])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let wurm = s.find_on_battlefield(P1, &SIEGE_WURM).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BEASTIE_BEATDOWN,
        vec![Target::Object(bear), Target::Object(wurm)],
        Payment::from_pool(),
    ));
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(
        s.object(bear)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2
    );
    let wurm = s.find_on_battlefield(P1, &SIEGE_WURM).unwrap();
    assert_eq!(s.object(wurm).unwrap().damage, 4);
}

/// Disturbing Mirth: "When this enchantment enters, you may sacrifice
/// another enchantment or creature. If you do, draw two cards." Sacrificing
/// draws; declining doesn't.
#[test]
fn disturbing_mirth_draws_two_if_you_sacrifice() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .hand(P0, &[DISTURBING_MIRTH])
            .library(P0, &[ISLAND, ISLAND, ISLAND])
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    let s = build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &DISTURBING_MIRTH,
        vec![],
        Payment::from_pool(),
    )));
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert_eq!(s.player(P0).hand.len(), 2);

    let s = build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &DISTURBING_MIRTH,
        vec![],
        Payment::from_pool(),
    )));
    let s = choose(&s, P0, vec![]);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).hand.len(), 0);
}

/// Disturbing Mirth: "another": with nothing else to sacrifice, it can't
/// sacrifice itself and nothing is drawn.
#[test]
fn disturbing_mirth_cannot_sacrifice_itself() {
    let s = Scenario::new()
        .hand(P0, &[DISTURBING_MIRTH])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &DISTURBING_MIRTH,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.find_on_battlefield(P0, &DISTURBING_MIRTH).is_some());
    assert_eq!(s.player(P0).hand.len(), 0);
}

/// Disturbing Mirth: "When you sacrifice this enchantment, manifest dread."
/// Sacrificed to Sawblade Skinripper.
#[test]
fn disturbing_mirth_manifests_dread_when_sacrificed() {
    let s = Scenario::new()
        .battlefield(P0, &[DISTURBING_MIRTH, SAWBLADE_SKINRIPPER])
        .library(P0, &[LIGHTNING_BOLT, BEAR_CUB, ISLAND])
        .mana(P0, ManaType::Red, 2)
        .build();
    let mirth = s.find_on_battlefield(P0, &DISTURBING_MIRTH).unwrap();
    let skinripper = s.find_on_battlefield(P0, &SAWBLADE_SKINRIPPER).unwrap();
    let i = ability_index(&s, skinripper, "Sacrifice another creature or enchantment");
    let s = activate(
        &s,
        P0,
        skinripper,
        i,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(mirth)],
            ..Payment::from_pool()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    let bolt = s.player(P0).library[0];
    let s = choose(&s, P0, vec![bolt]);
    let manifested = *s.battlefield.last().unwrap();
    assert!(s.object(manifested).unwrap().face_down);
    assert_eq!(s.player(P0).graveyard.len(), 2, "Mirth and the milled card");
}

/// Drag to the Roots: "Delirium — This spell costs {2} less to cast as long
/// as there are four or more card types among cards in your graveyard.
/// Destroy target nonland permanent." Without delirium it costs {2}{B}{G}.
#[test]
fn drag_to_the_roots_costs_less_with_delirium() {
    let two = |yard: &[OracleId]| {
        Scenario::new()
            .battlefield(P1, &[GRIZZLY_BEARS])
            .graveyard(P0, yard)
            .hand(P0, &[DRAG_TO_THE_ROOTS])
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Green, 1)
            .build()
    };
    let s = two(&[]);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &DRAG_TO_THE_ROOTS,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "{{B}}{{G}} isn't enough without delirium"
    );
    let s = two(&DELIRIUM_YARD);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DRAG_TO_THE_ROOTS,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Drag to the Roots: "target nonland permanent": a land isn't legal.
#[test]
fn drag_to_the_roots_cannot_target_a_land() {
    let s = Scenario::new()
        .battlefield(P1, &[FOREST])
        .hand(P0, &[DRAG_TO_THE_ROOTS])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &DRAG_TO_THE_ROOTS,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Sawblade Skinripper: "{2}, Sacrifice another creature or enchantment:
/// Put a +1/+1 counter on this creature." It can't sacrifice itself.
#[test]
fn sawblade_skinripper_sacrifices_another_creature_for_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[SAWBLADE_SKINRIPPER, BEAR_CUB])
        .mana(P0, ManaType::Red, 2)
        .build();
    let skinripper = s.find_on_battlefield(P0, &SAWBLADE_SKINRIPPER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, skinripper, "Sacrifice another creature or enchantment");
    let sac = |id| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    };
    assert!(activate(&s, P0, skinripper, i, vec![], sac(skinripper)).is_err());
    let s = resolve_top(&activate(&s, P0, skinripper, i, vec![], sac(bear)).unwrap());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert_eq!(
        s.object(skinripper)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

/// Sawblade Skinripper: "At the beginning of your end step, if you
/// sacrificed one or more permanents this turn, this creature deals that
/// much damage to any target." One permanent sacrificed: 1 damage; none
/// sacrificed: no trigger.
#[test]
fn sawblade_skinripper_deals_damage_equal_to_permanents_sacrificed() {
    let s = Scenario::new()
        .battlefield(P0, &[SAWBLADE_SKINRIPPER, BEAR_CUB])
        .mana(P0, ManaType::Red, 2)
        .build();
    let skinripper = s.find_on_battlefield(P0, &SAWBLADE_SKINRIPPER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, skinripper, "Sacrifice another creature or enchantment");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            skinripper,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(bear)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    let s = advance_until(&s, |s| {
        s.turn.step == Step::End
            && (matches!(s.pending, Some(Decision::TriggerTargets { .. })) || !s.stack.is_empty())
    });
    let s = resolve_top(&pick_trigger_target(&s, Target::Player(P1), &[]));
    assert_eq!(s.player(P1).life, 19);

    let quiet = Scenario::new()
        .battlefield(P0, &[SAWBLADE_SKINRIPPER])
        .build();
    let quiet = advance_until(&quiet, |s| s.turn.step == Step::End);
    assert!(quiet.stack.is_empty() && quiet.pending.is_none());
}

fn gremlins(s: &GameState, player: PlayerId) -> Vec<ObjectId> {
    s.battlefield
        .iter()
        .copied()
        .filter(|id| {
            let o = s.object(*id).unwrap();
            o.controller == player && s.characteristics(*id).unwrap().has_subtype("Gremlin")
        })
        .collect()
}

/// Runs P0's turn to the first postcombat main phase (survival's second
/// main phase), stopping with its trigger waiting for targets or on the
/// stack.
fn to_second_main(s: &GameState) -> GameState {
    advance_until(s, |s| {
        s.turn.step == Step::PostcombatMain && (s.pending.is_some() || !s.stack.is_empty())
    })
}

/// Fear of Infinity: "This creature can't block."
#[test]
fn fear_of_infinity_cannot_block() {
    let s = Scenario::new().battlefield(P0, &[FEAR_OF_INFINITY]).build();
    let fear = s.find_on_battlefield(P0, &FEAR_OF_INFINITY).unwrap();
    assert!(s.cant_block(fear));
    assert!(s.has_keyword(fear, Keyword::Flying) && s.has_keyword(fear, Keyword::Lifelink));
}

/// Fear of Infinity: "Eerie — Whenever an enchantment you control enters
/// and whenever you fully unlock a Room, you may return this card from your
/// graveyard to your hand." Works from the graveyard, and it's a "may".
#[test]
fn fear_of_infinity_returns_from_the_graveyard_on_eerie() {
    let s = Scenario::new()
        .graveyard(P0, &[FEAR_OF_INFINITY])
        .card_in_hand(P0, test_enchantment())
        .build();
    let s = cast_test_enchantment(&s);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let yes = option(&s, P0, 1);
    assert!(yes.find_in_hand(P0, &FEAR_OF_INFINITY).is_some());
    assert!(yes.find_in_graveyard(P0, &FEAR_OF_INFINITY).is_none());
    let no = option(&s, P0, 0);
    assert!(no.find_in_graveyard(P0, &FEAR_OF_INFINITY).is_some());
}

/// Fear of Infinity: the full-unlock half of eerie.
#[test]
fn fear_of_infinity_returns_when_you_fully_unlock_a_room() {
    let s = Scenario::new()
        .battlefield(P0, &[SURGICAL_SUITE_HOSPITAL_ROOM])
        .unlocked(P0, &SURGICAL_SUITE_HOSPITAL_ROOM, &[SplitHalf::Left])
        .graveyard(P0, &[FEAR_OF_INFINITY])
        .mana(P0, ManaType::White, 4)
        .build();
    let room = s
        .find_on_battlefield(P0, &SURGICAL_SUITE_HOSPITAL_ROOM)
        .unwrap();
    let s = unlock_door(&s, P0, room, SplitHalf::Right);
    let s = option(&resolve_top(&s), P0, 1);
    assert!(s.find_in_hand(P0, &FEAR_OF_INFINITY).is_some());
}

/// Gremlin Tamer: "Eerie — ... create a 1/1 red Gremlin creature token."
/// An enchantment entering.
#[test]
fn gremlin_tamer_makes_a_gremlin_when_an_enchantment_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[GREMLIN_TAMER])
        .card_in_hand(P0, test_enchantment())
        .build();
    let s = resolve_top(&cast_test_enchantment(&s));
    let made = gremlins(&s, P0);
    assert_eq!(made.len(), 1);
    assert_eq!((s.power(made[0]), s.toughness(made[0])), (Some(1), Some(1)));
}

/// Gremlin Tamer: a full unlock makes a Gremlin; the first unlock of a
/// fully locked Room doesn't (it isn't a full unlock) and an opponent's
/// enchantment entering doesn't either.
#[test]
fn gremlin_tamer_makes_a_gremlin_only_when_a_room_is_fully_unlocked() {
    let s = Scenario::new()
        .battlefield(P0, &[GREMLIN_TAMER, SURGICAL_SUITE_HOSPITAL_ROOM])
        .unlocked(P0, &SURGICAL_SUITE_HOSPITAL_ROOM, &[SplitHalf::Left])
        .mana(P0, ManaType::White, 4)
        .build();
    let room = s
        .find_on_battlefield(P0, &SURGICAL_SUITE_HOSPITAL_ROOM)
        .unwrap();
    let s = unlock_door(&s, P0, room, SplitHalf::Right);
    let s = resolve_top(&s);
    assert_eq!(gremlins(&s, P0).len(), 1);

    let theirs = Scenario::new()
        .battlefield(P0, &[GREMLIN_TAMER])
        .active_player(P1)
        .card_in_hand(P1, test_enchantment())
        .build();
    let card = theirs.find_in_hand_named(P1, "Test Enchantment").unwrap();
    let theirs = resolve_top(&cast_from(&theirs, P1, card, vec![], Payment::default()).unwrap());
    assert!(theirs.stack.is_empty());
    assert!(gremlins(&theirs, P0).is_empty());
}

/// Growing Dread: "Flash. When this enchantment enters, manifest dread."
#[test]
fn growing_dread_manifests_dread_as_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[GROWING_DREAD])
        .library(P0, &[BEAR_CUB, LIGHTNING_BOLT, ISLAND])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &GROWING_DREAD,
        vec![],
        Payment::from_pool(),
    )));
    let bear = s.player(P0).library[0];
    let s = choose(&s, P0, vec![bear]);
    let id = *s.battlefield.last().unwrap();
    assert!(s.object(id).unwrap().face_down);
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

/// Growing Dread: "Whenever you turn a permanent face up, put a +1/+1
/// counter on it." Turning the manifested Bear Cub face up (for its mana
/// cost) puts a counter on it.
#[test]
fn growing_dread_puts_a_counter_on_a_permanent_you_turn_face_up() {
    let s = Scenario::new()
        .battlefield(P0, &[GROWING_DREAD, FOREST, FOREST])
        .card_in_hand(
            P0,
            CardDefinition::sorcery(OracleId::new("test-manifest"), "Test Manifest", "{0}")
                .spell(vec![], Effect::manifest_top(1)),
        )
        .library(P0, &[BEAR_CUB, ISLAND, ISLAND])
        .build();
    let card = s.find_in_hand_named(P0, "Test Manifest").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let manifested = *s.battlefield.last().unwrap();
    assert!(s.object(manifested).unwrap().face_down);
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = act(
        &s,
        GameAction::turn_face_up(P0, manifested)
            .payment(Payment::tap(&forests))
            .build(),
    );
    let s = resolve_top(&s);
    let o = s.object(manifested).unwrap();
    assert!(!o.face_down);
    assert_eq!(o.counter(&CounterKind::PlusOnePlusOne), 1);
    assert_eq!(
        (s.power(manifested), s.toughness(manifested)),
        (Some(3), Some(3))
    );
}

/// Intruding Soulrager: "{T}, Sacrifice a Room: This creature deals 2
/// damage to each opponent. Draw a card." Only a Room can be sacrificed.
#[test]
fn intruding_soulrager_sacrifices_a_room_to_drain() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[INTRUDING_SOULRAGER, SURGICAL_SUITE_HOSPITAL_ROOM, BEAR_CUB],
        )
        .unlocked(P0, &SURGICAL_SUITE_HOSPITAL_ROOM, &[SplitHalf::Left])
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let soulrager = s.find_on_battlefield(P0, &INTRUDING_SOULRAGER).unwrap();
    let room = s
        .find_on_battlefield(P0, &SURGICAL_SUITE_HOSPITAL_ROOM)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, soulrager, "Sacrifice a Room");
    let sac = |id| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::default()
    };
    assert!(activate(&s, P0, soulrager, i, vec![], sac(bear)).is_err());
    let s = resolve_top(&activate(&s, P0, soulrager, i, vec![], sac(room)).unwrap());
    assert!(
        s.find_on_battlefield(P0, &SURGICAL_SUITE_HOSPITAL_ROOM)
            .is_none()
    );
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.object(soulrager).unwrap().tapped);
}

/// Midnight Mayhem: "Create three 1/1 red Gremlin creature tokens. Gremlins
/// you control gain menace, lifelink, and haste until end of turn." Your
/// Gremlins (the tokens and one you already had) gain them; an opponent's
/// Gremlin and a non-Gremlin don't.
#[test]
fn midnight_mayhem_makes_three_gremlins_that_gain_abilities() {
    let gremlin =
        |name: &str| CardDefinition::creature(OracleId::new(name), name, "{0}", &["Gremlin"], 1, 1);
    let s = Scenario::new()
        .permanent(P0, gremlin("Old Gremlin"))
        .permanent(P1, gremlin("Their Gremlin"))
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[MIDNIGHT_MAYHEM])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::White, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MIDNIGHT_MAYHEM,
        vec![],
        Payment::from_pool(),
    ));
    let mine = gremlins(&s, P0);
    assert_eq!(mine.len(), 4, "three tokens and the Gremlin already there");
    for g in &mine {
        for k in [Keyword::Menace, Keyword::Lifelink, Keyword::Haste] {
            assert!(s.has_keyword(*g, k), "{k:?}");
        }
    }
    let theirs = gremlins(&s, P1)[0];
    assert!(!s.has_keyword(theirs, Keyword::Menace));
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(!s.has_keyword(bear, Keyword::Haste));
}

/// Wildfire Wickerfolk: "Delirium — This creature gets +1/+1 and has trample
/// as long as there are four or more card types among cards in your
/// graveyard."
#[test]
fn wildfire_wickerfolk_grows_with_delirium() {
    let without = Scenario::new()
        .battlefield(P0, &[WILDFIRE_WICKERFOLK])
        .graveyard(P0, &[FOREST, BEAR_CUB, LIGHTNING_BOLT])
        .build();
    let w = without
        .find_on_battlefield(P0, &WILDFIRE_WICKERFOLK)
        .unwrap();
    assert_eq!((without.power(w), without.toughness(w)), (Some(3), Some(2)));
    assert!(without.has_keyword(w, Keyword::Haste));
    assert!(!without.has_keyword(w, Keyword::Trample));
    let with = Scenario::new()
        .battlefield(P0, &[WILDFIRE_WICKERFOLK])
        .graveyard(P0, &DELIRIUM_YARD)
        .build();
    let w = with.find_on_battlefield(P0, &WILDFIRE_WICKERFOLK).unwrap();
    assert_eq!((with.power(w), with.toughness(w)), (Some(4), Some(3)));
    assert!(with.has_keyword(w, Keyword::Trample));
}

/// Skullsnap Nuisance: "Eerie — ... surveil 1." Putting the card into the
/// graveyard and keeping it on top.
#[test]
fn skullsnap_nuisance_surveils_on_eerie() {
    let s = Scenario::new()
        .battlefield(P0, &[SKULLSNAP_NUISANCE])
        .card_in_hand(P0, test_enchantment())
        .library(P0, &[LIGHTNING_BOLT, ISLAND])
        .build();
    let s = resolve_top(&cast_test_enchantment(&s));
    let bolt = s.player(P0).library[0];
    let to_graveyard = choose(&s, P0, vec![bolt]);
    assert!(
        to_graveyard
            .find_in_graveyard(P0, &LIGHTNING_BOLT)
            .is_some()
    );
    let kept = keep_all(&s);
    assert!(kept.find_in_graveyard(P0, &LIGHTNING_BOLT).is_none());
    assert_eq!(kept.player(P0).library.len(), 2);
}

/// The Swarmweaver: "When The Swarmweaver enters, create two 1/1 black and
/// green Insect creature tokens with flying."
#[test]
fn the_swarmweaver_creates_two_insects() {
    let s = Scenario::new()
        .hand(P0, &[THE_SWARMWEAVER])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &THE_SWARMWEAVER,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(insects(&s), 2);
    let token = s
        .battlefield
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Insect Token")
        .unwrap();
    assert_eq!((s.power(token), s.toughness(token)), (Some(1), Some(1)));
    assert!(!s.has_keyword(token, Keyword::Deathtouch));
}

/// The Swarmweaver: "Delirium — As long as there are four or more card
/// types among cards in your graveyard, Insects and Spiders you control get
/// +1/+1 and have deathtouch." Your Spider and Insect; not a Bear, not the
/// opponent's Spider.
#[test]
fn the_swarmweaver_boosts_insects_and_spiders_with_delirium() {
    let build = |yard: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[THE_SWARMWEAVER, BROODSPINNER, BEAR_CUB])
            .battlefield(P1, &[BROODSPINNER])
            .permanent(
                P0,
                CardDefinition::creature(
                    OracleId::new("test-bug"),
                    "Bug",
                    "{0}",
                    &["Insect"],
                    1,
                    1,
                ),
            )
            .graveyard(P0, yard)
            .build()
    };
    let without = build(&[FOREST]);
    let spider = without.find_on_battlefield(P0, &BROODSPINNER).unwrap();
    assert_eq!(without.power(spider), Some(2));
    assert!(!without.has_keyword(spider, Keyword::Deathtouch));

    let s = build(&DELIRIUM_YARD);
    let spider = s.find_on_battlefield(P0, &BROODSPINNER).unwrap();
    assert_eq!((s.power(spider), s.toughness(spider)), (Some(3), Some(4)));
    assert!(s.has_keyword(spider, Keyword::Deathtouch));
    let bug = s.find_on_battlefield_named(P0, "Bug").unwrap();
    assert_eq!((s.power(bug), s.toughness(bug)), (Some(2), Some(2)));
    assert!(s.has_keyword(bug, Keyword::Deathtouch));
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.power(bear), Some(2));
    assert!(!s.has_keyword(bear, Keyword::Deathtouch));
    let theirs = s.find_on_battlefield(P1, &BROODSPINNER).unwrap();
    assert_eq!(s.power(theirs), Some(2));
}

/// Victor, Valgavoth's Seneschal: "Eerie — ... surveil 2 if this is the
/// first time this ability has resolved this turn. If it's the second time,
/// each opponent discards a card. If it's the third time, put a creature
/// card from a graveyard onto the battlefield under your control."
#[test]
fn victor_does_something_different_each_time_eerie_resolves() {
    let s = Scenario::new()
        .battlefield(P0, &[VICTOR_VALGAVOTHS_SENESCHAL])
        .card_in_hand(P0, test_enchantment())
        .card_in_hand(P0, test_enchantment())
        .card_in_hand(P0, test_enchantment())
        .library(P0, &[LIGHTNING_BOLT, ISLAND, ISLAND])
        .hand(P1, &[FOREST])
        .graveyard(P1, &[BEAR_CUB])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .build();
    // First: surveil 2, nothing discarded.
    let s = resolve_top(&cast_test_enchantment(&s));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Surveil { .. },
            ..
        })
    ));
    let s = keep_all(&s);
    assert_eq!(s.player(P1).hand.len(), 1);
    // Second: each opponent discards a card, no surveil.
    let s = resolve_top(&cast_test_enchantment(&s));
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert_eq!(s.player(P1).hand.len(), 0);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    // Third: a creature card from a graveyard, under your control.
    let s = resolve_top(&cast_test_enchantment(&s));
    let bear = s
        .player(P1)
        .graveyard
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(&BEAR_CUB))
        .unwrap();
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Nashi, Searcher in the Dark: "Whenever Nashi deals combat damage to a
/// player, you mill that many cards. You may put any number of legendary
/// and/or enchantment cards from among them into your hand. If you put no
/// cards into your hand this way, put a +1/+1 counter on Nashi." A Room (an
/// enchantment) and a legendary creature (Nashi herself) both go to hand;
/// a Bear Cub is not chosen.
#[test]
fn nashi_puts_legendary_and_enchantment_cards_into_hand() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[NASHI_SEARCHER_IN_THE_DARK])
        .library(
            P0,
            &[
                SURGICAL_SUITE_HOSPITAL_ROOM,
                NASHI_SEARCHER_IN_THE_DARK,
                BEAR_CUB,
            ],
        )
        .build();
    let nashi = s
        .find_on_battlefield(P0, &NASHI_SEARCHER_IN_THE_DARK)
        .unwrap();
    let s = attack(&s, P0, &[nashi], P1);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).graveyard.len(), 2);
    let room = s
        .find_in_graveyard(P0, &SURGICAL_SUITE_HOSPITAL_ROOM)
        .unwrap();
    let legend = s
        .find_in_graveyard(P0, &NASHI_SEARCHER_IN_THE_DARK)
        .unwrap();
    let s = choose(&s, P0, vec![room, legend]);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(
        s.object(nashi)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0
    );
}

/// Nashi: nothing legendary or enchantment among the milled cards, or none
/// chosen: a +1/+1 counter on Nashi.
#[test]
fn nashi_gets_a_counter_if_no_card_goes_to_hand() {
    let build = || {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[NASHI_SEARCHER_IN_THE_DARK])
            .library(P0, &[BEAR_CUB, SURGICAL_SUITE_HOSPITAL_ROOM, ISLAND])
            .build()
    };
    let s = build();
    let nashi = s
        .find_on_battlefield(P0, &NASHI_SEARCHER_IN_THE_DARK)
        .unwrap();
    let to_mill = |s: &GameState| {
        resolve_top(&advance_until(&attack(s, P0, &[nashi], P1), |s| {
            !s.stack.is_empty()
        }))
    };
    // Bear Cub and the Room are milled: choosing nothing.
    let chosen_none = choose(&to_mill(&s), P0, vec![]);
    assert_eq!(chosen_none.player(P0).hand.len(), 0);
    assert_eq!(
        chosen_none
            .object(nashi)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    // Only Bear Cub and an Island milled: no legal card to choose.
    let nothing = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[NASHI_SEARCHER_IN_THE_DARK])
        .library(P0, &[BEAR_CUB, ISLAND, ISLAND])
        .build();
    let nashi = nothing
        .find_on_battlefield(P0, &NASHI_SEARCHER_IN_THE_DARK)
        .unwrap();
    let nothing = resolve_top(&advance_until(&attack(&nothing, P0, &[nashi], P1), |s| {
        !s.stack.is_empty()
    }));
    let nothing = advance_until(&nothing, |s| s.pending.is_none());
    assert_eq!(nothing.player(P0).hand.len(), 0);
    assert_eq!(
        nothing
            .object(nashi)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

/// Peer Past the Veil: "Discard your hand. Then draw X cards, where X is
/// the number of card types among cards in your graveyard." The discarded
/// Bear Cub and Forest join the Lightning Bolt: creature, land, instant.
#[test]
fn peer_past_the_veil_draws_a_card_per_type_after_discarding() {
    let s = Scenario::new()
        .hand(P0, &[PEER_PAST_THE_VEIL, BEAR_CUB, FOREST])
        .graveyard(P0, &[LIGHTNING_BOLT])
        .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PEER_PAST_THE_VEIL,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Peer Past the Veil with nothing in the graveyard to count: it draws
/// nothing (the hand is discarded, the spell itself isn't counted).
#[test]
fn peer_past_the_veil_with_an_empty_hand_and_graveyard_draws_nothing() {
    let s = Scenario::new()
        .hand(P0, &[PEER_PAST_THE_VEIL])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PEER_PAST_THE_VEIL,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 0);
}

/// Rite of the Moth: "Return target creature card from your graveyard to
/// the battlefield with a finality counter on it." Your own graveyard only.
#[test]
fn rite_of_the_moth_returns_a_creature_with_a_finality_counter() {
    let s = Scenario::new()
        .hand(P0, &[RITE_OF_THE_MOTH])
        .graveyard(P0, &[BEAR_CUB, FOREST])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let theirs = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    for bad in [forest, theirs] {
        assert!(
            try_cast(
                &s,
                P0,
                &RITE_OF_THE_MOTH,
                vec![Target::Object(bad)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
    let s = resolve_top(&cast(
        &s,
        P0,
        &RITE_OF_THE_MOTH,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let back = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.object(back).unwrap().counter(&CounterKind::finality()), 1);
}

/// Rite of the Moth: "Flashback {3}{W}{W}{B}": cast from the graveyard, then
/// exiled.
#[test]
fn rite_of_the_moth_has_flashback() {
    let s = Scenario::new()
        .graveyard(P0, &[RITE_OF_THE_MOTH, BEAR_CUB])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 3)
        .build();
    let rite = s.find_in_graveyard(P0, &RITE_OF_THE_MOTH).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = cast_from(
        &s,
        P0,
        rite,
        vec![Target::Object(bear)],
        Payment {
            alternative: Some(AlternativeCost::Flashback),
            ..Payment::from_pool()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P0, &RITE_OF_THE_MOTH).is_none());
    exiled(&s, &RITE_OF_THE_MOTH);
}

/// Shrewd Storyteller: "Survival — At the beginning of your second main
/// phase, if this creature is tapped, put a +1/+1 counter on target
/// creature." Tapped: a counter on Bear Cub; untapped: nothing.
#[test]
fn shrewd_storyteller_puts_a_counter_on_a_creature_when_tapped() {
    let s = Scenario::new()
        .step(Step::EndOfCombat)
        .battlefield_tapped(P0, &[SHREWD_STORYTELLER])
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = to_second_main(&s);
    let s = resolve_top(&pick_trigger_target(&s, Target::Object(bear), &[]));
    assert_eq!(
        s.object(bear)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );

    let untapped = Scenario::new()
        .step(Step::EndOfCombat)
        .battlefield(P0, &[SHREWD_STORYTELLER, BEAR_CUB])
        .build();
    let untapped = advance_until(&untapped, |s| {
        s.turn.step == Step::PostcombatMain && s.priority.is_some()
    });
    assert!(untapped.stack.is_empty() && untapped.pending.is_none());
}

/// Shroudstomper: "Whenever this creature enters or attacks, each opponent
/// loses 2 life. You gain 2 life and draw a card." Both on entering and on
/// attacking.
#[test]
fn shroudstomper_drains_when_it_enters_and_when_it_attacks() {
    let s = Scenario::new()
        .hand(P0, &[SHROUDSTOMPER])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SHROUDSTOMPER,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 22);
    assert_eq!(s.player(P0).hand.len(), 1);

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SHROUDSTOMPER])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .build();
    let stomper = s.find_on_battlefield(P0, &SHROUDSTOMPER).unwrap();
    let s = resolve_top(&attack(&s, P0, &[stomper], P1));
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 22);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Restricted Office: "When you unlock this door, destroy all creatures with
/// power 3 or greater." Cast as Restricted Office: Siege Wurm (5) dies,
/// both Bears (2) survive.
#[test]
fn restricted_office_destroys_creatures_with_power_three_or_more() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SIEGE_WURM, GRIZZLY_BEARS])
        .hand(P0, &[RESTRICTED_OFFICE_LECTURE_HALL])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = cast_room_half(
        &s,
        P0,
        &RESTRICTED_OFFICE_LECTURE_HALL,
        SplitHalf::Left,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert!(s.find_on_battlefield(P1, &SIEGE_WURM).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// Lecture Hall: "Other permanents you control have hexproof." Only while
/// that door is unlocked, and not for the Room itself or the opponent's
/// permanents.
#[test]
fn lecture_hall_gives_other_permanents_you_control_hexproof() {
    let s = Scenario::new()
        .battlefield(P0, &[RESTRICTED_OFFICE_LECTURE_HALL, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unlocked(P0, &RESTRICTED_OFFICE_LECTURE_HALL, &[SplitHalf::Right])
        .build();
    let room = s
        .find_on_battlefield(P0, &RESTRICTED_OFFICE_LECTURE_HALL)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(bear, Keyword::Hexproof));
    assert!(!s.has_keyword(room, Keyword::Hexproof));
    assert!(!s.has_keyword(theirs, Keyword::Hexproof));

    let locked = Scenario::new()
        .battlefield(P0, &[RESTRICTED_OFFICE_LECTURE_HALL, BEAR_CUB])
        .unlocked(P0, &RESTRICTED_OFFICE_LECTURE_HALL, &[SplitHalf::Left])
        .build();
    let bear = locked.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(!locked.has_keyword(bear, Keyword::Hexproof));
}

/// Roaring Furnace: "When you unlock this door, this Room deals damage equal
/// to the number of cards in your hand to target creature an opponent
/// controls." Three other cards in hand: 3 damage; your own creature isn't
/// a legal target.
#[test]
fn roaring_furnace_deals_damage_equal_to_cards_in_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SIEGE_WURM])
        .hand(
            P0,
            &[ROARING_FURNACE_STEAMING_SAUNA, ISLAND, ISLAND, FOREST],
        )
        .mana(P0, ManaType::Red, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let wurm = s.find_on_battlefield(P1, &SIEGE_WURM).unwrap();
    let s = cast_room_half(
        &s,
        P0,
        &ROARING_FURNACE_STEAMING_SAUNA,
        SplitHalf::Left,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = pick_trigger_target(&s, Target::Object(wurm), &[Target::Object(bear)]);
    let s = resolve_top(&s);
    assert_eq!(s.object(wurm).unwrap().damage, 3);
}

/// Steaming Sauna: "You have no maximum hand size. At the beginning of your
/// end step, draw a card." Only while that door is unlocked.
#[test]
fn steaming_sauna_draws_at_your_end_step_and_removes_the_hand_size_limit() {
    let s = Scenario::new()
        .battlefield(P0, &[ROARING_FURNACE_STEAMING_SAUNA])
        .unlocked(P0, &ROARING_FURNACE_STEAMING_SAUNA, &[SplitHalf::Right])
        .library(P0, &[ISLAND, ISLAND])
        .build();
    assert_eq!(s.max_hand_size(P0), None);
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);

    let locked = Scenario::new()
        .battlefield(P0, &[ROARING_FURNACE_STEAMING_SAUNA])
        .unlocked(P0, &ROARING_FURNACE_STEAMING_SAUNA, &[SplitHalf::Left])
        .library(P0, &[ISLAND, ISLAND])
        .build();
    assert_eq!(locked.max_hand_size(P0), Some(7));
    let locked = advance_until(&locked, |s| s.turn.step == Step::End);
    assert!(locked.stack.is_empty());
}

/// Rip, Spawn Hunter: "Survival — At the beginning of your second main
/// phase, if Rip is tapped, reveal the top X cards of your library, where X
/// is its power. Put any number of creature and/or Vehicle cards with
/// different powers from among them into your hand. Put the rest on the
/// bottom of your library in a random order." The top four: two power-2
/// creatures can't both be taken; a creature and a Vehicle with different
/// powers can; the fifth card stays on top.
#[test]
fn rip_spawn_hunter_takes_cards_with_different_powers() {
    let s = Scenario::new()
        .step(Step::EndOfCombat)
        .battlefield_tapped(P0, &[RIP_SPAWN_HUNTER])
        .library(
            P0,
            &[
                GRIZZLY_BEARS,
                BEAR_CUB,
                SPOTCYCLE_SCOUTER,
                FOREST,
                CRAW_WURM,
            ],
        )
        .build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let cub = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    let scouter = find_in_library(&s, P0, &SPOTCYCLE_SCOUTER).unwrap();
    let wurm = find_in_library(&s, P0, &CRAW_WURM).unwrap();
    let refused = apply(
        &s,
        GameAction::ChooseObjects {
            player: P0,
            objects: vec![bears, cub],
        },
        &ApplyFlags::NONE,
    );
    assert!(refused.is_err(), "same power");
    let refused = apply(
        &s,
        GameAction::ChooseObjects {
            player: P0,
            objects: vec![wurm],
        },
        &ApplyFlags::NONE,
    );
    assert!(refused.is_err(), "only the top four");
    let s = choose(&s, P0, vec![bears, scouter]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &SPOTCYCLE_SCOUTER).is_some());
    assert_eq!(
        s.player(P0).library.first(),
        Some(&wurm),
        "the rest to the bottom"
    );
    assert_eq!(s.player(P0).library.len(), 3);
}

/// Undead Sprinter: "You may cast this card from your graveyard if a
/// non-Zombie creature died this turn. If you do, this creature enters with
/// a +1/+1 counter on it." A Zombie dying doesn't allow it; a non-Zombie
/// does, and it enters with the counter.
#[test]
fn undead_sprinter_returns_after_a_non_zombie_dies() {
    let s = Scenario::new()
        .graveyard(P0, &[UNDEAD_SPRINTER])
        .battlefield(P1, &[WALKING_CORPSE, BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Black, 1)
        .build();
    let sprinter = s.find_in_graveyard(P0, &UNDEAD_SPRINTER).unwrap();
    let corpse = s.find_on_battlefield(P1, &WALKING_CORPSE).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let bolt = |s: &GameState, target| {
        let s = cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(target)],
            Payment::from_pool(),
        );
        advance_until(&s, |s| s.stack.is_empty())
    };
    let s = bolt(&s, corpse);
    assert!(s.find_on_battlefield(P1, &WALKING_CORPSE).is_none());
    let refused = cast_from(&s, P0, sprinter, vec![], Payment::from_pool());
    assert!(refused.is_err(), "only a Zombie died");
    let s = bolt(&s, cub);
    let s = resolve_top(&cast_from(&s, P0, sprinter, vec![], Payment::from_pool()).unwrap());
    let sprinter = s.find_on_battlefield(P0, &UNDEAD_SPRINTER).unwrap();
    assert_eq!(
        s.object(sprinter)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    assert_eq!(s.power(sprinter), Some(3));
}

/// Undead Sprinter cast from hand enters without the counter.
#[test]
fn undead_sprinter_from_hand_has_no_counter() {
    let s = Scenario::new()
        .hand(P0, &[UNDEAD_SPRINTER])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNDEAD_SPRINTER,
        vec![],
        Payment::from_pool(),
    ));
    let sprinter = s.find_on_battlefield(P0, &UNDEAD_SPRINTER).unwrap();
    assert_eq!(s.power(sprinter), Some(2));
    assert!(s.has_keyword(sprinter, Keyword::Haste));
    assert!(s.has_keyword(sprinter, Keyword::Trample));
}

/// Kaito, Bane of Nightmares: "Ninjutsu {1}{U}{B}" and "During your turn,
/// as long as Kaito has one or more loyalty counters on him, he's a 3/4
/// Ninja creature and has hexproof." Swapped in for an unblocked Bear Cub,
/// he enters with his loyalty (306.5b), tapped and attacking as a 3/4
/// creature with hexproof, and deals 3 combat damage.
#[test]
fn kaito_bane_of_nightmares_ninjutsu() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, ISLAND, ISLAND, SWAMP])
        .hand(P0, &[KAITO_BANE_OF_NIGHTMARES])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[cub], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = act(&s, GameAction::declare_blockers(P1, vec![]).build());
    let card = s.find_in_hand(P0, &KAITO_BANE_OF_NIGHTMARES).unwrap();
    let index = ability_index(&s, card, "Ninjutsu");
    let mut lands = s.find_all_on_battlefield(P0, &ISLAND);
    lands.extend(s.find_all_on_battlefield(P0, &SWAMP));
    let s = activate(
        &s,
        P0,
        card,
        index,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Return(cub)],
            ..Payment::tap(&lands)
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    let kaito = s
        .find_on_battlefield(P0, &KAITO_BANE_OF_NIGHTMARES)
        .unwrap();
    let o = s.object(kaito).unwrap();
    assert_eq!(o.counter(&CounterKind::Loyalty), 4);
    assert!(o.tapped);
    assert_eq!(o.attacking, Some(AttackTarget::Player(P1)));
    let c = s.characteristics(kaito).unwrap();
    assert_eq!(c.types, vec![CardType::Creature]);
    assert!(c.has_subtype("Ninja"));
    assert!(s.has_keyword(kaito, Keyword::Hexproof));
    assert_eq!(s.power(kaito), Some(3));
    assert_eq!(s.toughness(kaito), Some(4));
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 17);
}

/// Kaito on the opponent's turn isn't a creature; on yours he's a 3/4 Ninja
/// creature and not a planeswalker (rule 205.1a), so damage dealt to him is
/// marked on him and removes no loyalty counters (120.3c, 120.3e).
#[test]
fn kaito_bane_of_nightmares_is_a_creature_only_on_your_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[KAITO_BANE_OF_NIGHTMARES])
        .build();
    let kaito = s
        .find_on_battlefield(P0, &KAITO_BANE_OF_NIGHTMARES)
        .unwrap();
    assert!(!s.characteristics(kaito).unwrap().is_creature());

    let s = Scenario::new()
        .battlefield(P0, &[KAITO_BANE_OF_NIGHTMARES])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let kaito = s
        .find_on_battlefield(P0, &KAITO_BANE_OF_NIGHTMARES)
        .unwrap();
    let c = s.characteristics(kaito).unwrap();
    assert_eq!(c.types, vec![CardType::Creature]);
    assert_eq!(c.subtypes, vec!["Ninja".to_string()]);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(kaito)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let o = s.object(kaito).unwrap();
    assert_eq!(o.counter(&CounterKind::Loyalty), 4);
    assert_eq!(o.damage, 3);
    assert!(
        s.find_on_battlefield(P0, &KAITO_BANE_OF_NIGHTMARES)
            .is_some()
    );
}

/// Kaito's +1: "You get an emblem with 'Ninjas you control get +1/+1.'"
/// Kaito, a Ninja during your turn, is then 4/5.
#[test]
fn kaito_bane_of_nightmares_plus_one_emblem() {
    let s = Scenario::new()
        .battlefield(P0, &[KAITO_BANE_OF_NIGHTMARES])
        .build();
    let kaito = s
        .find_on_battlefield(P0, &KAITO_BANE_OF_NIGHTMARES)
        .unwrap();
    let index = ability_index(&s, kaito, "+1: You get an emblem");
    let s = resolve_top(&activate(&s, P0, kaito, index, vec![], Payment::default()).unwrap());
    assert_eq!(s.object(kaito).unwrap().counter(&CounterKind::Loyalty), 5);
    assert_eq!(s.power(kaito), Some(4));
    assert_eq!(s.toughness(kaito), Some(5));
}

/// Kaito's 0: "Surveil 2. Then draw a card for each opponent who lost life
/// this turn." The opponent lost life: one card.
#[test]
fn kaito_bane_of_nightmares_zero_draws_for_opponents_who_lost_life() {
    let s = Scenario::new()
        .battlefield(P0, &[KAITO_BANE_OF_NIGHTMARES])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .library(P0, &[FOREST, FOREST, ISLAND])
        .build();
    let kaito = s
        .find_on_battlefield(P0, &KAITO_BANE_OF_NIGHTMARES)
        .unwrap();
    let index = ability_index(&s, kaito, "0: Surveil 2");
    let quiet = resolve_top(&activate(&s, P0, kaito, index, vec![], Payment::default()).unwrap());
    let quiet = keep_all(&quiet);
    assert_eq!(quiet.player(P0).hand.len(), 1, "only the Bolt");

    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = resolve_top(&activate(&s, P0, kaito, index, vec![], Payment::default()).unwrap());
    let s = keep_all(&s);
    assert_eq!(s.player(P0).hand.len(), 1, "drew one");
}

/// Kaito's −2: "Tap target creature. Put two stun counters on it."
#[test]
fn kaito_bane_of_nightmares_minus_two_stuns() {
    let s = Scenario::new()
        .battlefield(P0, &[KAITO_BANE_OF_NIGHTMARES])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let kaito = s
        .find_on_battlefield(P0, &KAITO_BANE_OF_NIGHTMARES)
        .unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, kaito, "−2: Tap target creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            kaito,
            index,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    let o = s.object(bears).unwrap();
    assert!(o.tapped);
    assert_eq!(o.counter(&CounterKind::Named("stun".into())), 2);
    assert_eq!(s.object(kaito).unwrap().counter(&CounterKind::Loyalty), 2);
}

/// Rule 701.17c: Nashi finds cards milled into exile.
#[test]
fn nashi_finds_cards_milled_into_exile() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[NASHI_SEARCHER_IN_THE_DARK])
        .battlefield(P1, &[REST_IN_PEACE])
        .library(P0, &[BEAR_CUB, SURGICAL_SUITE_HOSPITAL_ROOM, ISLAND])
        .build();
    let nashi = s
        .find_on_battlefield(P0, &NASHI_SEARCHER_IN_THE_DARK)
        .unwrap();
    let s = advance_until(&attack(&s, P0, &[nashi], P1), |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    let room = s
        .exile
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.oracle_id == Some(SURGICAL_SUITE_HOSPITAL_ROOM))
        .unwrap();
    let s = choose(&s, P0, vec![room]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.power(nashi), Some(2), "no counter");
}
