//! Avatar: The Last Airbender Eternal (TLE) green cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// How many permanents `player` controls with this name.
fn named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .count()
}

fn food() -> CardDefinition {
    cards::token(&cards::token_ids::FOOD).unwrap()
}

/// A free instant in P0's hand with this effect on one target permanent.
fn free_instant(name: &str, effect: Effect) -> CardDefinition {
    CardDefinition::instant(OracleId::new(name), name, "{0}")
        .spell(vec![TargetSpec::permanent()], effect)
}

/// P0 casts the test card named `name` on `target`, and it resolves.
fn cast_free(s: &GameState, name: &str, target: ObjectId) -> GameState {
    let card = s.find_in_hand_named(P0, name).unwrap();
    resolve_top(&cast_from(s, P0, card, vec![obj(target)], Payment::from_pool()).unwrap())
}

/// Swampbenders: a Forest P0 controls is a Swamp too; the Swamps on the
/// battlefield count whoever controls them.
#[test]
fn swampbenders_counts_every_swamp_and_makes_yours_swamps() {
    let s = Scenario::new()
        .battlefield(P0, &[SWAMPBENDERS, FOREST, SWAMP])
        .battlefield(P1, &[SWAMP, PLAINS])
        .build();
    let forest = bf(&s, P0, &FOREST);
    assert_eq!(pt(&s, bf(&s, P0, &SWAMPBENDERS)), (3, 3));
    assert!(s.characteristics(forest).unwrap().has_subtype("Swamp"));
    assert!(s.characteristics(forest).unwrap().has_subtype("Forest"));
    assert!(
        !s.characteristics(bf(&s, P1, &PLAINS))
            .unwrap()
            .has_subtype("Swamp"),
        "an opponent's land"
    );
    // Its Swamp type gives it "{T}: Add {B}" (rule 305.6).
    assert_eq!(s.abilities_of(forest).len(), 2);
}

/// Uncle's Musings with `white` white mana among the four.
fn musings(white: u32) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[UNCLES_MUSINGS])
        .graveyard(P0, &[BEAR_CUB, FOREST, LIGHTNING_BOLT, ORNITHOPTER])
        .mana(P0, ManaType::Green, 4 - white)
        .mana(P0, ManaType::White, white)
        .build();
    resolve_top(&cast(&s, P0, &UNCLES_MUSINGS, vec![], Payment::from_pool()))
}

#[test]
fn uncles_musings_returns_a_permanent_card_per_color() {
    let s = musings(1);
    let card = |id: &OracleId| s.find_in_graveyard(P0, id).unwrap();
    let (bear, forest, thopter) = (card(&BEAR_CUB), card(&FOREST), card(&ORNITHOPTER));
    let pick = |objects: Vec<ObjectId>| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects,
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(pick(vec![bear, forest, thopter]).is_err(), "two colors");
    assert!(
        pick(vec![card(&LIGHTNING_BOLT)]).is_err(),
        "not a permanent card"
    );
    let two = pick(vec![bear, forest]).unwrap();
    assert_eq!(two.player(P0).hand.len(), 2);
    assert_eq!(two.player(P0).graveyard.len(), 2);
    assert_eq!(exiled_owned_by(&two, P0).len(), 1, "Uncle's Musings");
    // "Up to".
    let none = pick(vec![]).unwrap();
    assert!(none.player(P0).hand.is_empty());
    assert_eq!(exiled_owned_by(&none, P0).len(), 1);
}

#[test]
fn uncles_musings_cast_for_one_color_returns_one() {
    let s = musings(0);
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bear, forest]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    assert_eq!(choose(&s, P0, vec![bear]).player(P0).hand.len(), 1);
}

/// Animal Attendant's mana puts a +1/+1 counter on a non-Human creature
/// it's spent on, and on nothing else.
#[test]
fn animal_attendant_grows_non_human_creatures() {
    let run = |creature: OracleId, mana: ManaType| {
        let s = Scenario::new()
            .battlefield(P0, &[ANIMAL_ATTENDANT])
            .hand(P0, std::slice::from_ref(&creature))
            .mana(P0, ManaType::Colorless, 1)
            .build();
        let attendant = bf(&s, P0, &ANIMAL_ATTENDANT);
        let s = activate_for_mana(&s, P0, attendant, 0, Payment::from_pool(), mana).unwrap();
        let s = play(&s, P0, &creature, vec![]);
        counters(&s, bf(&s, P0, &creature))
    };
    assert_eq!(run(BEAR_CUB, ManaType::Green), 1);
    assert_eq!(run(INVASION_REINFORCEMENTS, ManaType::White), 0, "a Human");
}

fn tea() -> GameState {
    Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[THE_ART_OF_TEA, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 1)
        .build()
}

#[test]
fn the_art_of_tea_grows_up_to_one_creature_and_makes_food() {
    let s = tea();
    let bear = bf(&s, P0, &BEAR_CUB);
    let one = play(&s, P0, &THE_ART_OF_TEA, vec![obj(bear)]);
    assert_eq!(counters(&one, bear), 1);
    assert_eq!(named(&one, P0, "Food Token"), 1);
    let none = play(&s, P0, &THE_ART_OF_TEA, vec![]);
    assert_eq!(counters(&none, bear), 0);
    assert_eq!(named(&none, P0, "Food Token"), 1);
    assert!(
        try_cast(
            &s,
            P0,
            &THE_ART_OF_TEA,
            vec![obj(bf(&s, P1, &SAVANNAH_LIONS))],
            Payment::from_pool()
        )
        .is_err(),
        "a creature you control"
    );
}

/// The ruling: with its only target gone it doesn't resolve, Food and all.
#[test]
fn the_art_of_tea_makes_no_food_when_its_target_is_gone() {
    let s = tea();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = cast(
        &s,
        P0,
        &THE_ART_OF_TEA,
        vec![obj(bear)],
        Payment::from_pool(),
    );
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![obj(bear)]);
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    assert_eq!(named(&s, P0, "Food Token"), 0);
}

/// Avatar Kyoshi: at the beginning of combat on P0's turn, earthbend 8 and
/// the land untaps; hexproof only during P0's turn.
#[test]
fn avatar_kyoshi_earthbends_eight_and_untaps() {
    let s = Scenario::new()
        .battlefield(P0, &[AVATAR_KYOSHI_EARTHBENDER])
        .battlefield_tapped(P0, &[FOREST])
        .build();
    let kyoshi = bf(&s, P0, &AVATAR_KYOSHI_EARTHBENDER);
    let forest = bf(&s, P0, &FOREST);
    assert!(s.has_keyword(kyoshi, Keyword::Hexproof));
    let s = advance_until(&s, |s| s.pending.is_some());
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(forest)]));
    assert_eq!(pt(&s, forest), (8, 8));
    assert!(!s.object(forest).unwrap().tapped);

    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[AVATAR_KYOSHI_EARTHBENDER, FOREST])
        .build();
    assert!(!s.has_keyword(bf(&s, P0, &AVATAR_KYOSHI_EARTHBENDER), Keyword::Hexproof));
    // No trigger on the opponent's turn.
    advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
}

/// Bison Whistle activated with `top` on top of the library, resolved up to
/// its first question.
fn whistle(top: OracleId) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, &[BISON_WHISTLE])
        .library(P0, &[top, FOREST])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let card = s.player(P0).library[0];
    let s = use_ability(&s, P0, &BISON_WHISTLE, "{1}, {T}", vec![]).unwrap();
    (resolve_top(&s), card)
}

#[test]
fn bison_whistle_puts_a_bison_onto_the_battlefield_or_into_hand() {
    let (asked, appa) = whistle(APPA_LOYAL_SKY_BISON);
    let s = choose(&asked, P0, vec![appa]);
    bf(&s, P0, &APPA_LOYAL_SKY_BISON);
    assert!(
        !matches!(s.pending, Some(Decision::EffectChoice { .. })),
        "nothing more is asked about it: {:?}",
        s.pending
    );
    // Left there, it's a creature card too.
    let s = choose(&asked, P0, vec![]);
    assert!(s.pending.is_some());
    let hand = choose(&s, P0, vec![appa]);
    assert!(hand.find_in_hand(P0, &APPA_LOYAL_SKY_BISON).is_some());
    let top = choose(&s, P0, vec![]);
    assert!(top.pending.is_none());
    assert_eq!(top.player(P0).library[0], appa);
}

#[test]
fn bison_whistle_takes_another_creature_card_into_hand() {
    let (asked, bear) = whistle(BEAR_CUB);
    let s = choose(&asked, P0, vec![bear]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    let s = choose(&asked, P0, vec![]);
    assert!(
        s.pending.is_none(),
        "a creature card never goes to the graveyard"
    );
    assert_eq!(s.player(P0).library[0], bear);
}

#[test]
fn bison_whistle_may_bin_a_noncreature_card() {
    let (asked, bolt) = whistle(LIGHTNING_BOLT);
    let s = choose(&asked, P0, vec![bolt]);
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
    let s = choose(&asked, P0, vec![]);
    assert_eq!(s.player(P0).library[0], bolt);
}

/// A changeling instant is a Bison card (rule 702.73a), but it can't be put
/// onto the battlefield (304.4), and it isn't a creature card.
#[test]
fn bison_whistle_bins_a_bison_instant() {
    let (asked, inversion) = whistle(NAMELESS_INVERSION);
    let s = choose(&asked, P0, vec![inversion]);
    assert!(s.find_in_graveyard(P0, &NAMELESS_INVERSION).is_some());
    assert!(s.pending.is_none());
}

/// Bosco counts himself, not an opponent's legendary creature.
#[test]
fn bosco_makes_a_food_per_legendary_creature_and_eats_them() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[ISAMARU_HOUND_OF_KONDA, BEAR_CUB])
        .battlefield(P1, &[BORBORYGMOS])
        .hand(P0, &[BOSCO_JUST_A_BEAR])
        .build();
    let s = resolve_top(&play(&s, P0, &BOSCO_JUST_A_BEAR, vec![]));
    assert_eq!(named(&s, P0, "Food Token"), 2);
    let bosco = bf(&s, P0, &BOSCO_JUST_A_BEAR);
    let food = s.find_on_battlefield_named(P0, "Food Token").unwrap();
    let i = ability_index(&s, bosco, "Sacrifice a Food");
    assert!(activate(&s, P0, bosco, i, vec![], Payment::from_pool()).is_err());
    let s = resolve_top(&activate(&s, P0, bosco, i, vec![], sacrificing(food)).unwrap());
    assert_eq!(counters(&s, bosco), 2);
    assert!(s.has_keyword(bosco, Keyword::Trample));
    assert_eq!(named(&s, P0, "Food Token"), 1);
}

/// Bumi's Feast Lecture counts the Food it makes, and only P0's Foods.
#[test]
fn bumis_feast_lecture_earthbends_twice_your_foods() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[FOREST])
        .permanent(P0, food())
        .permanent(P1, food())
        .hand(P0, &[BUMIS_FEAST_LECTURE])
        .build();
    let forest = bf(&s, P0, &FOREST);
    let s = play(&s, P0, &BUMIS_FEAST_LECTURE, vec![obj(forest)]);
    assert_eq!(named(&s, P0, "Food Token"), 2);
    assert_eq!(pt(&s, forest), (4, 4));
}

/// The ruling: with its land gone the spell doesn't resolve, Food and all.
#[test]
fn bumis_feast_lecture_makes_no_food_when_its_land_is_gone() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[FOREST])
        .hand(P0, &[BUMIS_FEAST_LECTURE])
        .card_in_hand(
            P0,
            free_instant("Crumble", Effect::Destroy(Objects::Target(0))),
        )
        .build();
    let forest = bf(&s, P0, &FOREST);
    let s = cast(
        &s,
        P0,
        &BUMIS_FEAST_LECTURE,
        vec![obj(forest)],
        Payment::from_pool(),
    );
    let s = resolve_top(&cast_free(&s, "Crumble", forest));
    assert!(s.stack.is_empty());
    assert_eq!(named(&s, P0, "Food Token"), 0);
}

#[test]
fn the_cabbage_merchant_gets_food_from_opposing_noncreature_spells() {
    let s = plenty(Scenario::new(), P1)
        .active_player(P1)
        .battlefield(P0, &[THE_CABBAGE_MERCHANT])
        .hand(P1, &[ORNITHOPTER, DIVINATION])
        .unknown_library(P1, 5)
        .build();
    let s = cast(&s, P1, &ORNITHOPTER, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "a creature spell");
    let s = cast(
        &resolve_top(&s),
        P1,
        &DIVINATION,
        vec![],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2);
    assert_eq!(named(&resolve_top(&s), P0, "Food Token"), 1);
}

/// Each creature that deals combat damage to P0 costs a Food token; a Food
/// that isn't a token is safe.
#[test]
fn the_cabbage_merchant_loses_a_food_token_per_creature() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[THE_CABBAGE_MERCHANT])
        .permanent(P0, food())
        .permanent(P0, food())
        .permanent(P0, food())
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let s = to_declare_attackers(&s);
    let attackers = [bf(&s, P1, &BEAR_CUB), bf(&s, P1, &SAVANNAH_LIONS)];
    let s = attack(&s, P1, &attackers, P0);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.stack.len(), 2);
    let mut s = s;
    while !s.stack.is_empty() {
        s = resolve_top(&s);
        if s.pending.is_some() {
            let food = s.find_on_battlefield_named(P0, "Food Token").unwrap();
            s = choose(&s, P0, vec![food]);
        }
    }
    assert_eq!(named(&s, P0, "Food Token"), 1);
    assert_eq!(s.player(P0).life, 16, "no life from the Foods");
}

/// "Sacrifice a Food token": a Food that isn't a token stays.
#[test]
fn the_cabbage_merchant_keeps_a_nontoken_food() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[THE_CABBAGE_MERCHANT, GINGERBRUTE])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let s = attack(&to_declare_attackers(&s), P1, &[bf(&s, P1, &BEAR_CUB)], P0);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(s.pending.is_none() && s.stack.is_empty());
    bf(&s, P0, &GINGERBRUTE);
}

#[test]
fn the_cabbage_merchant_taps_two_foods_for_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_CABBAGE_MERCHANT])
        .permanent(P0, food())
        .permanent(P0, food())
        .build();
    let merchant = bf(&s, P0, &THE_CABBAGE_MERCHANT);
    let foods: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Food Token")
        .map(|o| o.id)
        .collect();
    let i = s.abilities_of(merchant).len() - 1;
    assert!(
        activate_for_mana(&s, P0, merchant, i, tapping(&foods[..1]), ManaType::Blue).is_err(),
        "two Foods"
    );
    let s = activate_for_mana(&s, P0, merchant, i, tapping(&foods), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert!(foods.iter().all(|f| s.object(*f).unwrap().tapped));
}

/// The ruling: the two instances may target the same land or two lands.
#[test]
fn cracked_earth_technique_earthbends_one_land_twice_or_two_lands() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[FOREST, PLAINS])
        .hand(P0, &[CRACKED_EARTH_TECHNIQUE])
        .build();
    let (forest, plains) = (bf(&s, P0, &FOREST), bf(&s, P0, &PLAINS));
    let same = play(
        &s,
        P0,
        &CRACKED_EARTH_TECHNIQUE,
        vec![obj(forest), obj(forest)],
    );
    assert_eq!(pt(&same, forest), (6, 6));
    assert!(!same.is_creature(plains));
    assert_eq!(same.player(P0).life, 23);
    let both = play(
        &s,
        P0,
        &CRACKED_EARTH_TECHNIQUE,
        vec![obj(forest), obj(plains)],
    );
    assert_eq!(pt(&both, forest), (3, 3));
    assert_eq!(pt(&both, plains), (3, 3));
}

/// Creeping Crystal Coating: +0/+3, and the enchanted creature itself has
/// the attack trigger.
#[test]
fn creeping_crystal_coating_feeds_the_attacker() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &CREEPING_CRYSTAL_COATING, P0, &BEAR_CUB)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    assert_eq!(pt(&s, bear), (2, 5));
    let s = attack(&to_declare_attackers(&s), P0, &[bear], P1);
    assert_eq!(s.stack.len(), 1);
    assert_eq!(named(&resolve_top(&s), P0, "Food Token"), 1);
}

/// Crystalline Armor counts P0's lands, whoever controls the creature.
#[test]
fn crystalline_armor_counts_its_controllers_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, PLAINS])
        .battlefield(P1, &[BEAR_CUB, FOREST])
        .attached(P0, &CRYSTALLINE_ARMOR, P1, &BEAR_CUB)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    assert_eq!(pt(&s, bear), (5, 5));
    assert!(s.has_keyword(bear, Keyword::Trample));
}

/// Elephant-Mandrill: each player gets a Food; at combat it grows for each
/// artifact the opponent controls, for the turn.
#[test]
fn elephant_mandrill_feeds_everyone_and_grows_with_their_artifacts() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[ORNITHOPTER])
        .battlefield(P1, &[ORNITHOPTER])
        .hand(P0, &[ELEPHANT_MANDRILL])
        .build();
    let s = resolve_top(&play(&s, P0, &ELEPHANT_MANDRILL, vec![]));
    assert_eq!(named(&s, P0, "Food Token"), 1);
    assert_eq!(named(&s, P1, "Food Token"), 1);
    let mandrill = bf(&s, P0, &ELEPHANT_MANDRILL);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
    let s = resolve_top(&s);
    assert_eq!(pt(&s, mandrill), (5, 4), "a Thopter and a Food");
}

/// Hei Bai enters with `library` in P0's library.
fn hei_bai(library: &[OracleId]) -> GameState {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[HEI_BAI_FOREST_GUARDIAN])
        .library(P0, library)
        .build();
    resolve_top(&play(&s, P0, &HEI_BAI_FOREST_GUARDIAN, vec![]))
}

#[test]
fn hei_bai_may_put_the_first_shrine_onto_the_battlefield() {
    let asked = hei_bai(&[
        FOREST,
        HONDEN_OF_SEEING_WINDS,
        SANCTUM_OF_STONE_FANGS,
        BEAR_CUB,
    ]);
    assert!(asked.pending.is_some());
    let s = option(&asked, P0, 1);
    bf(&s, P0, &HONDEN_OF_SEEING_WINDS);
    assert!(
        s.find_on_battlefield(P0, &SANCTUM_OF_STONE_FANGS).is_none(),
        "only the first Shrine revealed"
    );
    assert_eq!(s.player(P0).library.len(), 3, "the rest is shuffled in");
    let s = option(&asked, P0, 0);
    assert!(s.find_on_battlefield(P0, &HONDEN_OF_SEEING_WINDS).is_none());
    assert_eq!(s.player(P0).library.len(), 4);
}

#[test]
fn hei_bai_asks_nothing_without_a_shrine() {
    let s = hei_bai(&[FOREST, BEAR_CUB]);
    assert!(s.pending.is_none() && s.stack.is_empty());
    assert_eq!(s.player(P0).library.len(), 2);
}

/// One Spirit for each legendary enchantment P0 controls: not an
/// opponent's, not a nonlegendary one, not a legendary creature.
#[test]
fn hei_bai_makes_a_spirit_per_legendary_enchantment() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(
            P0,
            &[
                HEI_BAI_FOREST_GUARDIAN,
                HONDEN_OF_SEEING_WINDS,
                SANCTUM_OF_STONE_FANGS,
                MASTERS_GUIDANCE,
            ],
        )
        .battlefield(P1, &[HONDEN_OF_SEEING_WINDS])
        .build();
    let s = use_ability(&s, P0, &HEI_BAI_FOREST_GUARDIAN, "{T}: For each", vec![]).unwrap();
    assert_eq!(named(&resolve_top(&s), P0, "Spirit Token"), 2);
}

#[test]
fn kyoshi_warrior_exemplars_pump_the_team_with_eight_lands() {
    let run = |lands: usize| {
        let s = Scenario::new()
            .battlefield(P0, &vec![FOREST; lands])
            .battlefield(P0, &[KYOSHI_WARRIOR_EXEMPLARS, BEAR_CUB])
            .build();
        let warriors = bf(&s, P0, &KYOSHI_WARRIOR_EXEMPLARS);
        let s = attack(&to_declare_attackers(&s), P0, &[warriors], P1);
        let s = resolve_stack(&s);
        (pt(&s, warriors), pt(&s, bf(&s, P0, &BEAR_CUB)))
    };
    assert_eq!(run(8), ((6, 5), (4, 4)));
    assert_eq!(run(7), ((4, 3), (2, 2)));
}

/// Master's Guidance: two legendary attackers trigger it once; any attacking
/// creatures can be its targets, up to two of them.
#[test]
fn masters_guidance_grows_two_attackers() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                MASTERS_GUIDANCE,
                ISAMARU_HOUND_OF_KONDA,
                BORBORYGMOS,
                BEAR_CUB,
                SAVANNAH_LIONS,
            ],
        )
        .build();
    let s = to_declare_attackers(&s);
    let (hound, cyclops, bear, lions) = (
        bf(&s, P0, &ISAMARU_HOUND_OF_KONDA),
        bf(&s, P0, &BORBORYGMOS),
        bf(&s, P0, &BEAR_CUB),
        bf(&s, P0, &SAVANNAH_LIONS),
    );
    let two = attack(&s, P0, &[hound, cyclops, bear], P1);
    let pick = |targets: Vec<Target>| {
        apply(
            &two,
            GameAction::ChooseTargets {
                player: P0,
                targets,
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(pick(vec![obj(lions)]).is_err(), "not attacking");
    assert!(pick(vec![obj(hound), obj(cyclops), obj(bear)]).is_err());
    let grown = resolve_top(&pick(vec![obj(hound), obj(bear)]).unwrap());
    assert_eq!(counters(&grown, hound), 1);
    assert_eq!(counters(&grown, bear), 1);
    assert_eq!(counters(&grown, cyclops), 0);
    assert!(pick(vec![]).is_ok(), "up to two");
    let one = attack(&s, P0, &[hound, bear], P1);
    assert!(one.pending.is_none() && one.stack.is_empty(), "one legend");
}

#[test]
fn masters_guidance_draws_with_a_four_power_creature() {
    let draws = |creature: OracleId| {
        let s = Scenario::new()
            .battlefield(P0, &[MASTERS_GUIDANCE, creature])
            .unknown_library(P0, 3)
            .build();
        through_end_step(&s).player(P0).hand.len()
    };
    assert_eq!(draws(BORBORYGMOS), 1);
    assert_eq!(draws(BEAR_CUB), 0);
}

/// Solid Ground: its own earthbend 3 puts four counters, and two of them
/// put five; an opponent's permanents get no more.
#[test]
fn solid_ground_adds_a_counter_to_your_permanents() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[FOREST, SOLID_GROUND])
        .hand(P0, &[SOLID_GROUND])
        .battlefield(P1, &[BEAR_CUB])
        .card_in_hand(
            P0,
            free_instant(
                "Grow",
                Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(1),
                },
            ),
        )
        .build();
    let forest = bf(&s, P0, &FOREST);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = play(&s, P0, &SOLID_GROUND, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(forest)]));
    assert_eq!(pt(&s, forest), (5, 5));
    assert_eq!(counters(&cast_free(&s, "Grow", bear), bear), 1);
    // A noncreature permanent counts too.
    let ground = bf(&s, P0, &SOLID_GROUND);
    assert_eq!(counters(&cast_free(&s, "Grow", ground), ground), 3);
}

/// The ruling: a permanent P0 controls that would enter with +1/+1 counters
/// enters with one more.
#[test]
fn solid_ground_adds_to_counters_a_permanent_enters_with() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[SOLID_GROUND])
        .hand(P0, &[KALONIAN_HYDRA])
        .build();
    let s = play(&s, P0, &KALONIAN_HYDRA, vec![]);
    assert_eq!(counters(&s, bf(&s, P0, &KALONIAN_HYDRA)), 5);
}

/// Tale of Katara and Toph: a creature's first tap in P0's turn, not its
/// second, and not in an opponent's turn.
#[test]
fn tale_of_katara_and_toph_rewards_the_first_tap() {
    let tap = || free_instant("Tap", Effect::Tap(Objects::Target(0)));
    let scenario = |tale: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, tale)
            .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
            .card_in_hand(P0, tap())
            .card_in_hand(P0, tap())
            .card_in_hand(P0, tap())
            .card_in_hand(P0, free_instant("Untap", Effect::Untap(Objects::Target(0))))
    };
    let s = scenario(&[TALE_OF_KATARA_AND_TOPH]).build();
    let (bear, lions) = (bf(&s, P0, &BEAR_CUB), bf(&s, P0, &SAVANNAH_LIONS));
    let s = resolve_stack(&cast_free(&s, "Tap", bear));
    assert_eq!(counters(&s, bear), 1);
    let s = cast_free(&cast_free(&s, "Untap", bear), "Tap", bear);
    assert!(s.stack.is_empty(), "its second time this turn");
    let s = resolve_stack(&cast_free(&s, "Tap", lions));
    assert_eq!(counters(&s, lions), 1, "each creature has its own first");

    let s = scenario(&[TALE_OF_KATARA_AND_TOPH])
        .active_player(P1)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = cast_free(&s, "Tap", bear);
    assert!(s.object(bear).unwrap().tapped);
    assert!(s.stack.is_empty(), "not your turn");
}

/// A creature that became tapped before it had the ability doesn't do so
/// "for the first time" later that turn.
#[test]
fn tale_of_katara_and_toph_counts_taps_before_it_entered() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[TALE_OF_KATARA_AND_TOPH])
        .card_in_hand(P0, free_instant("Tap", Effect::Tap(Objects::Target(0))))
        .card_in_hand(P0, free_instant("Tap", Effect::Tap(Objects::Target(0))))
        .card_in_hand(P0, free_instant("Untap", Effect::Untap(Objects::Target(0))))
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = cast_free(&cast_free(&s, "Tap", bear), "Untap", bear);
    let s = play(&s, P0, &TALE_OF_KATARA_AND_TOPH, vec![]);
    assert!(cast_free(&s, "Tap", bear).stack.is_empty());
}

/// Casts a creature from P0's hand with a Forest on the battlefield and
/// aims its entering earthbend at the Forest.
fn earthbend_on_entering(card: &OracleId) -> (GameState, ObjectId) {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[FOREST])
        .hand(P0, std::slice::from_ref(card))
        .build();
    let forest = bf(&s, P0, &FOREST);
    let s = play(&s, P0, card, vec![]);
    (
        resolve_top(&choose_targets(&s, P0, vec![obj(forest)])),
        forest,
    )
}

#[test]
fn bumi_eclectic_earthbender_grows_land_creatures() {
    let (s, forest) = earthbend_on_entering(&BUMI_ECLECTIC_EARTHBENDER);
    assert_eq!(pt(&s, forest), (1, 1));

    let s = Scenario::new()
        .battlefield(P0, &[BUMI_ECLECTIC_EARTHBENDER, FOREST, PLAINS])
        .hand(P0, &[ROCKALANCHE])
        .mana(P0, ManaType::Green, 3)
        .build();
    let bumi = bf(&s, P0, &BUMI_ECLECTIC_EARTHBENDER);
    let (forest, plains) = (bf(&s, P0, &FOREST), bf(&s, P0, &PLAINS));
    let s = play(&s, P0, &ROCKALANCHE, vec![obj(forest)]);
    let s = resolve_top(&attack(&to_declare_attackers(&s), P0, &[bumi], P1));
    assert_eq!(pt(&s, forest), (3, 3));
    assert_eq!(counters(&s, bumi), 0, "not a land");
    assert_eq!(counters(&s, plains), 0, "not a creature");
}

#[test]
fn earthbending_student_gives_land_creatures_vigilance() {
    let (s, forest) = earthbend_on_entering(&EARTHBENDING_STUDENT);
    assert_eq!(pt(&s, forest), (2, 2));
    assert!(s.has_keyword(forest, Keyword::Vigilance));
    assert!(!s.has_keyword(bf(&s, P0, &EARTHBENDING_STUDENT), Keyword::Vigilance));
}

#[test]
fn eel_hounds_help_another_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[EEL_HOUNDS, BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let (hounds, bear) = (bf(&s, P0, &EEL_HOUNDS), bf(&s, P0, &BEAR_CUB));
    let s = attack(&to_declare_attackers(&s), P0, &[hounds], P1);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(hounds)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "another"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bear)]));
    assert_eq!(pt(&s, bear), (4, 4));
    assert!(s.has_keyword(bear, Keyword::Trample));
}

#[test]
fn match_the_odds_grows_the_ally_per_opposing_creature() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS, FOREST])
        .hand(P0, &[MATCH_THE_ODDS])
        .build();
    let s = play(&s, P0, &MATCH_THE_ODDS, vec![]);
    let ally = s.find_on_battlefield_named(P0, "Ally Token").unwrap();
    assert_eq!(pt(&s, ally), (3, 3));
}

#[test]
fn seismic_tutelage_doubles_counters_on_the_attacker() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 2)
        .hand(P0, &[SEISMIC_TUTELAGE])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&play(&s, P0, &SEISMIC_TUTELAGE, vec![obj(bear)]));
    assert_eq!(counters(&s, bear), 3);
    let s = resolve_top(&attack(&to_declare_attackers(&s), P0, &[bear], P1));
    assert_eq!(counters(&s, bear), 6);
}

/// `s` with P0 having `n` experience counters.
fn experienced(s: &GameState, n: u32) -> GameState {
    let mut s = s.clone();
    let counters = &mut s.player_mut(P0).counters;
    counters.insert(CounterKind::experience(), n);
    s
}

fn experience(s: &GameState) -> u32 {
    s.player(P0).counter(&CounterKind::experience())
}

/// Toph, Earthbending Master: landfall is experience, and attacking (with
/// anything) earthbends that much.
#[test]
fn toph_earthbending_master_learns_from_the_land() {
    let s = Scenario::new()
        .battlefield(P0, &[TOPH_EARTHBENDING_MASTER, GRIZZLY_BEARS, FOREST])
        .hand(P0, &[MOUNTAIN])
        .build();
    let s = resolve_top(&play_land(&s, P0, &MOUNTAIN));
    assert_eq!(experience(&s), 1);
    let (bears, forest) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &FOREST));
    let s = to_declare_attackers(&experienced(&s, 3));
    let s = attack(&s, P0, &[bears], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(forest)]));
    assert_eq!((pt(&s, forest), counters(&s, forest)), ((3, 3), 3));
    assert!(s.has_keyword(forest, Keyword::Haste));
}

/// Tectonic Split: half the lands you control, rounded up, are the cost, no
/// more and no fewer; those left make three mana of one color.
#[test]
fn tectonic_split_costs_half_the_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, MOUNTAIN])
        .battlefield(P1, &[ISLAND])
        .hand(P0, &[TECTONIC_SPLIT])
        .mana(P0, ManaType::Green, 6)
        .build();
    let lands = s.objects_matching(
        &ObjectFilter::permanent()
            .with_type(CardType::Land)
            .you_control(),
        P0,
        None,
    );
    let split = |n: usize| {
        let payment = Payment {
            additional: lands[..n]
                .iter()
                .map(|id| AdditionalCost::Sacrifice(*id))
                .collect(),
            ..Payment::from_pool()
        };
        try_cast(&s, P0, &TECTONIC_SPLIT, vec![], payment)
    };
    assert!(split(2).is_err());
    assert!(split(4).is_err());
    let s = resolve_top(&split(3).unwrap());
    let enchantment = bf(&s, P0, &TECTONIC_SPLIT);
    assert!(s.has_keyword(enchantment, Keyword::Hexproof));
    let left = lands[4];
    let i = s
        .abilities_of(left)
        .iter()
        .rposition(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let action = GameAction::activate(P0, left, i)
        .mana_choice(ManaType::Blue)
        .build();
    let s = act(&s, action);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 3);
}
