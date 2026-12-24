//! Behaviour tests for the blue Coldsnap (CSP) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Vexing Sphinx: "Cumulative upkeep—Discard a card."; "When this
/// creature dies, draw a card for each age counter on it." Not paying with
/// two counters (one card in hand, two needed): it's sacrificed and its
/// controller draws two.
#[test]
fn vexing_sphinx_draws_for_each_age_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[VEXING_SPHINX])
        .counters(P0, &VEXING_SPHINX, CounterKind::age(), 1)
        .step(Step::PrecombatMain)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let id = s.find_on_battlefield(P0, &VEXING_SPHINX).unwrap();
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    // Turn 3's draw hasn't happened: the hand is empty, nothing to discard.
    let s = resolve_top(&s);
    assert!(s.object(id).is_none(), "it can't be paid: sacrificed");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Survivor of the Unseen: "{T}: Draw two cards, then put a card from your
/// hand on top of your library."
#[test]
fn survivor_of_the_unseen_draws_two_and_puts_one_back() {
    let s = Scenario::new()
        .battlefield(P0, &[SURVIVOR_OF_THE_UNSEEN])
        .hand(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let id = s.find_on_battlefield(P0, &SURVIVOR_OF_THE_UNSEEN).unwrap();
    let index = ability_index(&s, id, "Draw two cards");
    let s = activate(&s, P0, id, index, vec![], Payment::default()).unwrap();
    let s = resolve_top(&s);
    let bears = s
        .player(P0)
        .hand
        .iter()
        .copied()
        .find(|&c| s.object(c).unwrap().card.oracle_id.as_ref() == Some(&GRIZZLY_BEARS))
        .unwrap();
    let s = choose(&s, P0, vec![bears]);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).library.len(), 9);
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Grizzly Bears");
}

/// Krovikan Whispers: "You control enchanted creature."; "When this Aura
/// is put into a graveyard from the battlefield, you lose 2 life for each
/// age counter on it." Not paying with one counter: the Aura goes, the
/// creature returns and its controller loses 2 life.
#[test]
fn krovikan_whispers_steals_a_creature_until_it_lapses() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[KROVIKAN_WHISPERS])
        .mana(P0, ManaType::Blue, 4)
        .step(Step::PrecombatMain)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P0,
        &KROVIKAN_WHISPERS,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.object(bears).unwrap().controller, P0);
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = pay(&resolve_top(&s), P0, None);
    assert_eq!(s.object(bears).unwrap().controller, P1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 18);
}

/// Thermal Flux: "Target snow permanent isn't snow until end of turn."
/// "Draw a card at the beginning of the next turn's upkeep." The land stays
/// a Forest and becomes snow again at end of turn; the draw comes next
/// upkeep. The first mode can't target a snow permanent.
#[test]
fn thermal_flux_unsnows_a_permanent_then_draws() {
    let s = Scenario::new()
        .battlefield(P1, &[SNOW_COVERED_FOREST])
        .hand(P0, &[THERMAL_FLUX])
        .mana(P0, ManaType::Blue, 1)
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .build();
    let forest = s.find_on_battlefield(P1, &SNOW_COVERED_FOREST).unwrap();
    let card = s.find_in_hand(P0, &THERMAL_FLUX).unwrap();
    let cast_mode = |mode: usize| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Object(forest)])
                .payment(Payment::from_pool())
                .mode(Some(mode))
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(cast_mode(0).is_err(), "it's already snow");
    let s = resolve_top(&cast_mode(1).unwrap());
    let chars = s.characteristics_arc(forest).unwrap();
    assert!(!chars.supertypes.contains(&Supertype::Snow));
    assert!(chars.supertypes.contains(&Supertype::Basic));
    assert!(chars.subtypes.iter().any(|t| t == "Forest"));
    let hand = s.player(P0).hand.len();
    let s = advance_until(&s, |s| s.turn.number == 2 && !s.stack.is_empty());
    assert!(
        s.characteristics_arc(forest)
            .unwrap()
            .supertypes
            .contains(&Supertype::Snow)
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 1);
}

/// P0 casts `spell` (with `targets`) and passes; P1 holds Commandeer.
fn p1_may_commandeer(
    sc: Scenario,
    spell: &OracleId,
    targets: Vec<Target>,
) -> (GameState, ObjectId) {
    let s = sc
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 3)
        .hand(P0, std::slice::from_ref(spell))
        .hand(P1, &[COMMANDEER])
        .build();
    let s = cast(&s, P0, spell, targets, Payment::from_pool());
    let id = s.stack[0].source_object();
    (
        apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap(),
        id,
    )
}

/// Commandeer: "Gain control of target noncreature spell. You may choose
/// new targets for it." Ruling: the new targets are chosen as its new
/// controller, and it goes to its owner's graveyard.
#[test]
fn commandeer_steals_a_spell_and_retargets_it() {
    let (s, spike) = p1_may_commandeer(
        Scenario::new().mana(P1, ManaType::Blue, 7),
        &LAVA_SPIKE,
        vec![Target::Player(P1)],
    );
    let s = resolve_top(&cast(
        &s,
        P1,
        &COMMANDEER,
        vec![Target::Object(spike)],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P1, vec![Target::Player(P0)]);
    assert_eq!(s.stack[0].controller, P1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 17);
    assert_eq!(s.player(P1).life, 20);
    assert!(s.find_in_graveyard(P0, &LAVA_SPIKE).is_some());
}

/// Commandeer: "(If that spell is an artifact, enchantment, or
/// planeswalker, the permanent enters under your control.)"; cast by
/// exiling two blue cards from hand rather than paying its mana cost.
#[test]
fn commandeer_for_two_blue_cards_takes_an_artifact_spell() {
    let (s, signet) = p1_may_commandeer(
        Scenario::new().hand(P1, &[COUNTERSPELL, DIVINATION, LIGHTNING_BOLT]),
        &SOL_RING,
        vec![],
    );
    let blue: Vec<ObjectId> = [COUNTERSPELL, DIVINATION]
        .iter()
        .map(|c| s.find_in_hand(P1, c).unwrap())
        .collect();
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    let card = s.find_in_hand(P1, &COMMANDEER).unwrap();
    let pay = |exiled: &[ObjectId]| Payment {
        alternative: Some(AlternativeCost::Printed),
        additional: exiled.iter().map(|c| AdditionalCost::Exile(*c)).collect(),
        ..Payment::default()
    };
    assert!(
        cast_from(
            &s,
            P1,
            card,
            vec![Target::Object(signet)],
            pay(&[blue[0], bolt])
        )
        .is_err(),
        "two blue cards"
    );
    let s =
        resolve_top(&cast_from(&s, P1, card, vec![Target::Object(signet)], pay(&blue)).unwrap());
    let s = resolve_top(&s);
    let ring = s
        .find_on_battlefield(P1, &SOL_RING)
        .expect("under P1's control");
    assert_eq!(s.object(ring).unwrap().owner, P0);
}

/// Commandeer can't target a creature spell.
#[test]
fn commandeer_cant_target_a_creature_spell() {
    let (s, bears) = p1_may_commandeer(
        Scenario::new()
            .mana(P0, ManaType::Green, 2)
            .mana(P1, ManaType::Blue, 7),
        &GRIZZLY_BEARS,
        vec![],
    );
    assert!(
        try_cast(
            &s,
            P1,
            &COMMANDEER,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on the battlefield"))
}

fn snow_lands(s: &GameState, p: PlayerId, n: usize) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name.starts_with("Snow-Covered") && !o.tapped)
        .map(|o| o.id)
        .take(n)
        .collect()
}

/// Resolves the stack; "may" prompts are accepted, a search takes the first
/// candidate, a payment is made with `P0`'s tapped-for-mana lands.
fn resolve(s: &GameState) -> GameState {
    let mut s = s.clone();
    for _ in 0..40 {
        s = match s.pending.clone() {
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::Optional { .. },
                ..
            }) => option(&s, player, 1),
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::ChooseCards { candidates, .. },
                ..
            }) => choose(&s, player, candidates.into_iter().take(1).collect()),
            Some(Decision::EffectChoice {
                player,
                choice:
                    EffectChoice::Sacrifice {
                        count, candidates, ..
                    },
                ..
            }) => choose(&s, player, candidates.into_iter().take(count).collect()),
            Some(other) => panic!("unexpected {other:?}"),
            None if !s.stack.is_empty() => resolve_top(&s),
            None => break,
        };
    }
    s
}

/// Adarkar Windform: "{1}{S}: Target creature loses flying until end of turn."
#[test]
fn adarkar_windform_removes_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[ADARKAR_WINDFORM, SNOW_COVERED_ISLAND, ISLAND])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let windform = bf(&s, P0, &ADARKAR_WINDFORM);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let island = bf(&s, P0, &ISLAND);
    let i = ability_index(&s, windform, "loses flying");
    assert!(
        activate(
            &s,
            P0,
            windform,
            i,
            vec![Target::Object(angel)],
            Payment::tap(&[island])
        )
        .is_err(),
        "the {{S}} needs a snow source"
    );
    let s = Scenario::new()
        .battlefield(P0, &[ADARKAR_WINDFORM, SNOW_COVERED_ISLAND, ISLAND])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let windform = bf(&s, P0, &ADARKAR_WINDFORM);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let snow = bf(&s, P0, &SNOW_COVERED_ISLAND);
    let island = bf(&s, P0, &ISLAND);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            windform,
            i,
            vec![Target::Object(angel)],
            Payment::tap(&[snow, island]),
        )
        .unwrap(),
    );
    assert!(!s.has_keyword(angel, Keyword::Flying));
}

/// Arcum Dagsson: "{T}: Target artifact creature's controller sacrifices it.
/// That player may search their library for a noncreature artifact card, put it
/// onto the battlefield, then shuffle."
#[test]
fn arcum_dagsson_trades_an_artifact_creature_for_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[ARCUM_DAGSSON])
        .battlefield(P1, &[ORNITHOPTER, GRIZZLY_BEARS])
        .library(P1, &[GOLDEN_EGG, ORNITHOPTER, FOREST])
        .build();
    let arcum = bf(&s, P0, &ARCUM_DAGSSON);
    let thopter = bf(&s, P1, &ORNITHOPTER);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, arcum, "artifact creature's controller");
    assert!(
        activate(
            &s,
            P0,
            arcum,
            i,
            vec![Target::Object(bears)],
            Payment::default()
        )
        .is_err(),
        "not an artifact creature"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            arcum,
            i,
            vec![Target::Object(thopter)],
            Payment::default(),
        )
        .unwrap(),
    );
    let s = resolve(&s);
    assert!(s.find_in_graveyard(P1, &ORNITHOPTER).is_some());
    assert!(
        s.find_on_battlefield(P1, &GOLDEN_EGG).is_some(),
        "found by its controller"
    );
    assert!(
        s.find_on_battlefield(P1, &ORNITHOPTER).is_none(),
        "an artifact creature isn't a legal search (the Egg's draw took it)"
    );
}

/// Balduvian Frostwaker: "{U}, {T}: Target snow land becomes a 2/2 blue
/// Elemental creature with flying. It's still a land."
#[test]
fn balduvian_frostwaker_animates_a_snow_land() {
    let s = Scenario::new()
        .battlefield(P0, &[BALDUVIAN_FROSTWAKER, SNOW_COVERED_ISLAND, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let waker = bf(&s, P0, &BALDUVIAN_FROSTWAKER);
    let snow = bf(&s, P0, &SNOW_COVERED_ISLAND);
    let forest = bf(&s, P0, &FOREST);
    let i = ability_index(&s, waker, "snow land becomes");
    assert!(
        activate(
            &s,
            P0,
            waker,
            i,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err(),
        "Forest isn't snow"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            waker,
            i,
            vec![Target::Object(snow)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let c = s.characteristics(snow).unwrap();
    assert!(c.types.contains(&CardType::Creature) && c.types.contains(&CardType::Land));
    assert_eq!((s.power(snow), s.toughness(snow)), (Some(2), Some(2)));
    assert!(s.has_keyword(snow, Keyword::Flying));
    assert_eq!(c.colors, vec![Color::Blue]);
}

/// Counterbalance: "Whenever an opponent casts a spell, you may reveal the top
/// card of your library. If you do, counter that spell if it has the same mana
/// value as the revealed card."
#[test]
fn counterbalance_counters_a_spell_with_the_same_mana_value() {
    for (top, countered) in [(GRIZZLY_BEARS, true), (HILL_GIANT, false)] {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[COUNTERBALANCE])
            .library(P0, &[top, FOREST])
            .hand(P1, &[GRIZZLY_BEARS])
            .mana(P1, ManaType::Green, 2)
            .build();
        let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
        let s = resolve(&s);
        assert_eq!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some(), countered);
        assert_eq!(
            s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some(),
            !countered
        );
    }
}

/// Counterbalance: declining the reveal leaves the spell alone, and a spell
/// with X counts X (Blaze with X=2 has mana value 3).
#[test]
fn counterbalance_may_decline_and_counts_x() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[COUNTERBALANCE])
        .library(P0, &[GRIZZLY_BEARS, FOREST])
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P1, ManaType::Green, 2)
        .build();
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    let s = resolve_top(&s);
    assert!(
        s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some(),
        "declined"
    );

    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[COUNTERBALANCE])
        .library(P0, &[SERRA_ANGEL, FOREST])
        .hand(P1, &[BLAZE])
        .mana(P1, ManaType::Red, 3)
        .build();
    let s = cast_x(
        &s,
        P1,
        &BLAZE,
        vec![Target::Player(P0)],
        2,
        Payment::from_pool(),
    );
    let s = resolve(&s);
    assert_eq!(
        s.player(P0).life,
        18,
        "Blaze (mana value 3) isn't countered by a mana value 5 card"
    );
}

/// Drelnoch: "Whenever this creature becomes blocked, you may draw two cards."
#[test]
fn drelnoch_draws_two_once_when_blocked() {
    let s = Scenario::new()
        .battlefield(P0, &[DRELNOCH])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .library(P0, &[FOREST; 6])
        .library(P1, &[FOREST; 6])
        .build();
    let drelnoch = bf(&s, P0, &DRELNOCH);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[drelnoch], P1);
    let s = to_declare_blockers(&s);
    let s = act(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![
                BlockDeclaration {
                    blocker: bears,
                    attacker: drelnoch,
                },
                BlockDeclaration {
                    blocker: giant,
                    attacker: drelnoch,
                },
            ],
        )
        .build(),
    );
    let s = resolve(&s);
    assert_eq!(s.player(P0).hand.len(), 2, "once, however many block it");
}

/// Frost Raptor: "{S}{S}: This creature gains shroud until end of turn."
#[test]
fn frost_raptor_gains_shroud_for_two_snow_mana() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                FROST_RAPTOR,
                SNOW_COVERED_ISLAND,
                SNOW_COVERED_ISLAND,
                ISLAND,
            ],
        )
        .build();
    let raptor = bf(&s, P0, &FROST_RAPTOR);
    let snow = snow_lands(&s, P0, 2);
    let island = bf(&s, P0, &ISLAND);
    let i = ability_index(&s, raptor, "shroud");
    assert!(
        activate(&s, P0, raptor, i, vec![], Payment::tap(&[snow[0], island])).is_err(),
        "only one of the two is snow mana"
    );
    let s = resolve_top(&activate(&s, P0, raptor, i, vec![], Payment::tap(&snow)).unwrap());
    assert!(s.has_keyword(raptor, Keyword::Shroud));
}

/// Frozen Solid: "Enchanted creature doesn't untap during its controller's
/// untap step. When enchanted creature is dealt damage, destroy it."
#[test]
fn frozen_solid_keeps_a_creature_tapped_and_destroys_it_when_damaged() {
    let s = Scenario::new()
        .battlefield_tapped(P1, &[HILL_GIANT])
        .attached(P0, &FROZEN_SOLID, P1, &HILL_GIANT)
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    let s = resolve(&s);
    assert!(
        s.find_in_graveyard(P1, &HILL_GIANT).is_some(),
        "2 damage doesn't kill a 3/3, the Aura does"
    );

    let s = Scenario::new()
        .step(Step::Untap)
        .active_player(P1)
        .battlefield_tapped(P1, &[HILL_GIANT])
        .attached(P0, &FROZEN_SOLID, P1, &HILL_GIANT)
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = advance_until(&s, |s| s.turn.step == Step::Draw);
    assert!(s.object(giant).unwrap().tapped);
}

/// Heidar, Rimewind Master: only with four or more snow permanents.
#[test]
fn heidar_bounces_a_permanent_with_four_snow_permanents() {
    for (snow, works) in [(3usize, false), (4, true)] {
        let s = Scenario::new()
            .battlefield(P0, &[HEIDAR_RIMEWIND_MASTER])
            .battlefield(P0, &vec![SNOW_COVERED_ISLAND; snow])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Colorless, 2)
            .build();
        let heidar = bf(&s, P0, &HEIDAR_RIMEWIND_MASTER);
        let bears = bf(&s, P1, &GRIZZLY_BEARS);
        let r = activate(
            &s,
            P0,
            heidar,
            0,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        );
        assert_eq!(r.is_ok(), works);
        if let Ok(s) = r {
            let s = resolve_top(&s);
            assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
        }
    }
}

/// Jokulmorder: enters tapped; sacrificed unless you sacrifice five lands;
/// doesn't untap normally; untaps (may) when you play an Island.
#[test]
fn jokulmorder_costs_five_lands_and_untaps_for_islands() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST])
        .hand(P0, &[JOKULMORDER, ISLAND])
        .mana(P0, ManaType::Blue, 7)
        .build();
    let lands = lands_of(&s);
    let s = resolve_top(&cast(&s, P0, &JOKULMORDER, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let s = choose(&s, P0, lands.clone());
    let j = bf(&s, P0, &JOKULMORDER);
    assert!(s.object(j).unwrap().tapped, "enters tapped");
    assert_eq!(lands_of(&s).len(), 0, "five lands sacrificed");
    let s = play_land(&s, P0, &ISLAND);
    let s = resolve(&s);
    assert!(!s.object(j).unwrap().tapped, "untapped by the Island");

    // Declining the lands sacrifices it.
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST])
        .hand(P0, &[JOKULMORDER])
        .mana(P0, ManaType::Blue, 7)
        .build();
    let s = resolve_top(&cast(&s, P0, &JOKULMORDER, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![]);
    assert!(s.find_on_battlefield(P0, &JOKULMORDER).is_none());
}

fn lands_of(s: &GameState) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == P0 && o.card.is_land() && o.card.name == "Forest")
        .map(|o| o.id)
        .collect()
}

/// Krovikan Mist: power and toughness equal the number of Illusions.
#[test]
fn krovikan_mist_counts_illusions_on_the_battlefield() {
    let s = Scenario::new()
        .battlefield(P0, &[KROVIKAN_MIST])
        .battlefield(P1, &[ADARKAR_WINDFORM, GRIZZLY_BEARS])
        .build();
    let mist = bf(&s, P0, &KROVIKAN_MIST);
    assert_eq!((s.power(mist), s.toughness(mist)), (Some(2), Some(2)));
    assert!(s.has_keyword(mist, Keyword::Flying));
}

/// Martyr of Frost: "{2}, Reveal X blue cards from your hand, Sacrifice this
/// creature: Counter target spell unless its controller pays {X}."
#[test]
fn martyr_of_frost_counters_unless_x_is_paid() {
    for (pay_x, countered) in [(false, true), (true, false)] {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[MARTYR_OF_FROST])
            .hand(P0, &[RUNE_SNAG, PERILOUS_RESEARCH])
            .hand(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Colorless, 2)
            .mana(P1, ManaType::Green, 4)
            .build();
        let martyr = bf(&s, P0, &MARTYR_OF_FROST);
        let blue: Vec<ObjectId> = s.player(P0).hand.clone();
        let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
        let bears = spell_at(&s, 0);
        let s = act(&s, GameAction::pass(P1));
        let i = ability_index(&s, martyr, "Counter target spell");
        let payment = Payment {
            additional: blue.iter().map(|c| AdditionalCost::Reveal(*c)).collect(),
            ..Payment::from_pool()
        };
        let s = activate_x(&s, P0, martyr, i, vec![Target::Object(bears)], payment, 2).unwrap();
        let s = resolve_top(&s);
        let s = match s.pending.clone() {
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::PayCost { .. },
                ..
            }) => {
                if pay_x {
                    pay(&s, player, Some(Payment::from_pool()))
                } else {
                    pay(&s, player, None)
                }
            }
            other => panic!("expected the payment, got {other:?}"),
        };
        let s = resolve(&s);
        assert_eq!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some(), countered);
        assert!(s.find_in_graveyard(P0, &MARTYR_OF_FROST).is_some());
    }
}

/// Perilous Research: "Draw two cards, then sacrifice a permanent."
#[test]
fn perilous_research_draws_then_sacrifices() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST])
        .hand(P0, &[PERILOUS_RESEARCH])
        .library(P0, &[FOREST; 4])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PERILOUS_RESEARCH,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.permanents().filter(|o| o.controller == P0).count(), 1);
}

/// Rimefeather Owl: its power and toughness are the number of snow
/// permanents; "{1}{S}: Put an ice counter on target permanent" makes it snow.
#[test]
fn rimefeather_owl_counts_snow_and_ices_permanents() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                RIMEFEATHER_OWL,
                SNOW_COVERED_ISLAND,
                SNOW_COVERED_ISLAND,
                FOREST,
            ],
        )
        .build();
    let owl = bf(&s, P0, &RIMEFEATHER_OWL);
    let forest = bf(&s, P0, &FOREST);
    assert_eq!(
        (s.power(owl), s.toughness(owl)),
        (Some(3), Some(3)),
        "itself and two snow lands"
    );
    let snow = snow_lands(&s, P0, 2);
    let i = ability_index(&s, owl, "ice counter");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            owl,
            i,
            vec![Target::Object(forest)],
            Payment::tap(&[snow[0], bf(&s, P0, &FOREST)]),
        )
        .unwrap(),
    );
    assert_eq!(
        s.power(owl),
        Some(4),
        "the Forest with an ice counter is snow"
    );
}

/// Rimewind Cryomancer: "{1}, {T}: Counter target activated ability. Activate
/// only if you control four or more snow permanents."
#[test]
fn rimewind_cryomancer_counters_an_activated_ability() {
    for (snow, works) in [(3usize, false), (4, true)] {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[RIMEWIND_CRYOMANCER])
            .battlefield(P0, &vec![SNOW_COVERED_ISLAND; snow])
            .battlefield(P1, &[SEAL_OF_FIRE])
            .mana(P0, ManaType::Colorless, 1)
            .build();
        let cryo = bf(&s, P0, &RIMEWIND_CRYOMANCER);
        let seal = bf(&s, P1, &SEAL_OF_FIRE);
        let s = act(
            &s,
            GameAction::activate(P1, seal, 0)
                .targets(vec![Target::Player(P0)])
                .build(),
        );
        let ability = s.stack.last().unwrap().ability_id.unwrap();
        let s = act(&s, GameAction::pass(P1));
        let r = activate(
            &s,
            P0,
            cryo,
            0,
            vec![Target::Object(ability)],
            Payment::from_pool(),
        );
        assert_eq!(r.is_ok(), works);
        if let Ok(s) = r {
            let s = resolve_top(&s);
            let s = resolve_top(&s);
            assert_eq!(s.player(P0).life, 20, "the ability was countered");
        }
    }
}

/// Rimewind Taskmage: "{1}, {T}: You may tap or untap target permanent.
/// Activate only if you control four or more snow permanents."
#[test]
fn rimewind_taskmage_taps_or_untaps_with_four_snow_permanents() {
    let s = Scenario::new()
        .battlefield(P0, &[RIMEWIND_TASKMAGE])
        .battlefield(P0, &vec![SNOW_COVERED_ISLAND; 4])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let taskmage = bf(&s, P0, &RIMEWIND_TASKMAGE);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            taskmage,
            0,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    // Either choice is offered; take the first (tap).
    let s = match s.pending.clone() {
        Some(Decision::EffectChoice {
            player,
            choice: EffectChoice::Optional { .. },
            ..
        }) => option(&s, player, 1),
        _ => s,
    };
    let s = match s.pending.clone() {
        Some(Decision::EffectChoice { player, .. }) => option(&s, player, 0),
        _ => s,
    };
    assert!(s.object(bears).unwrap().tapped);
}

/// Ronom Serpent: can't attack unless the defending player controls a snow
/// land; sacrificed when you control no snow lands.
#[test]
fn ronom_serpent_needs_snow_lands() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RONOM_SERPENT, SNOW_COVERED_ISLAND])
        .battlefield(P1, &[FOREST])
        .build();
    let serpent = bf(&s, P0, &RONOM_SERPENT);
    assert!(
        try_declare_attack(&s, P0, &[serpent], P1).is_err(),
        "no snow land for the defender"
    );
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RONOM_SERPENT, SNOW_COVERED_ISLAND])
        .battlefield(P1, &[SNOW_COVERED_ISLAND])
        .build();
    let serpent = bf(&s, P0, &RONOM_SERPENT);
    assert!(try_declare_attack(&s, P0, &[serpent], P1).is_ok());
    // No snow land of its own: sacrificed once a player passes priority.
    let s = Scenario::new()
        .battlefield(P0, &[RONOM_SERPENT, FOREST])
        .build();
    let s = act(&s, GameAction::pass(P0));
    let s = resolve(&s);
    assert!(s.find_on_battlefield(P0, &RONOM_SERPENT).is_none());
}

/// Rune Snag: "Counter target spell unless its controller pays {2} plus an
/// additional {2} for each card named Rune Snag in each graveyard."
#[test]
fn rune_snag_taxes_two_more_for_each_copy_in_a_graveyard() {
    for (copies, cost) in [(0usize, 2u32), (2, 6)] {
        let s = Scenario::new()
            .active_player(P1)
            .graveyard(P0, &vec![RUNE_SNAG; copies.min(1)])
            .graveyard(P1, &vec![RUNE_SNAG; copies.saturating_sub(1)])
            .hand(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[RUNE_SNAG])
            .mana(P1, ManaType::Green, 2 + cost)
            .mana(P0, ManaType::Blue, 2)
            .build();
        let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
        let bears = spell_at(&s, 0);
        let s = act(&s, GameAction::pass(P1));
        let s = cast(
            &s,
            P0,
            &RUNE_SNAG,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        );
        let s = resolve_top(&s);
        assert!(matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::PayCost { .. },
                ..
            })
        ));
        // Too little: the Bears are countered; the exact amount pays.
        let s = pay(&s, P1, Some(Payment::from_pool()));
        let s = resolve(&s);
        assert!(
            s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some(),
            "paid {{{cost}}}"
        );
    }
}

/// Counterbalance rulings: a spell with X counts X (Blaze with X=1 is mana
/// value 2, a revealed Blaze is 1); half of a split card has only that half's
/// mana value (Hit is 3, Hit // Run is 8).
#[test]
fn counterbalance_rulings_for_x_spells_and_split_cards() {
    // Revealed Blaze (mana value 1) counters Blaze with X=0, not X=1.
    for (x, countered) in [(0u32, true), (1, false)] {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[COUNTERBALANCE])
            .library(P0, &[BLAZE, FOREST])
            .hand(P1, &[BLAZE])
            .mana(P1, ManaType::Red, 1 + x)
            .build();
        let s = cast_x(
            &s,
            P1,
            &BLAZE,
            vec![Target::Player(P0)],
            x,
            Payment::from_pool(),
        );
        let s = resolve(&s);
        assert!(s.find_in_graveyard(P1, &BLAZE).is_some());
        assert_eq!(
            s.player(P0).life,
            if countered { 20 } else { 20 - x as i32 }
        );
    }
    // Hit is mana value 3: revealing the whole Hit // Run (8) doesn't counter it.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[COUNTERBALANCE, GRIZZLY_BEARS])
        .library(P0, &[HIT_RUN, FOREST])
        .hand(P1, &[HIT_RUN])
        .mana(P1, ManaType::Black, 1)
        .mana(P1, ManaType::Red, 1)
        .mana(P1, ManaType::Colorless, 1)
        .build();
    let id = s.find_in_hand(P1, &HIT_RUN).unwrap();
    let s = try_cast_half(&s, P1, id, SplitHalf::Left, vec![Target::Player(P0)], 0).unwrap();
    let s = resolve(&s);
    assert!(s.find_in_graveyard(P1, &HIT_RUN).is_some());
    assert!(
        s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some(),
        "Hit resolved: P0 sacrificed"
    );
    assert_eq!(s.player(P0).life, 18);
}

/// Balduvian Frostwaker ruling: the effect has no duration, so the land stays
/// a creature past the turn.
#[test]
fn balduvian_frostwaker_effect_lasts_beyond_the_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[BALDUVIAN_FROSTWAKER, SNOW_COVERED_ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .library(P0, &[FOREST; 6])
        .library(P1, &[FOREST; 6])
        .build();
    let waker = bf(&s, P0, &BALDUVIAN_FROSTWAKER);
    let snow = bf(&s, P0, &SNOW_COVERED_ISLAND);
    let i = ability_index(&s, waker, "snow land becomes");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            waker,
            i,
            vec![Target::Object(snow)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    assert!(
        s.characteristics(snow)
            .unwrap()
            .types
            .contains(&CardType::Creature)
    );
}

/// Rimefeather Owl ruling: it affects every permanent with an ice counter,
/// whoever put it there.
#[test]
fn rimefeather_owl_makes_any_iced_permanent_snow() {
    let s = Scenario::new()
        .battlefield(P0, &[RIMEFEATHER_OWL])
        .battlefield(P1, &[FOREST])
        .counters(P1, &FOREST, CounterKind::Named("ice".into()), 1)
        .build();
    let owl = bf(&s, P0, &RIMEFEATHER_OWL);
    assert_eq!(s.power(owl), Some(2));
}
