//! Behaviour tests for the red Outlaws of Thunder Junction (OTJ) cards:
//! each test casts, activates, triggers or attacks with the card and checks
//! the result against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Mine Raider: "When this creature enters, if you control another outlaw,
/// create a Treasure token." Another outlaw you control (a Mercenary token),
/// not itself and not the opponent's.
#[test]
fn mine_raider_makes_a_treasure_with_another_outlaw() {
    let mercenary =
        || mtg_engine::cards::tokens::token(&mtg_engine::cards::token_ids::MERCENARY).unwrap();
    let run = |mine: bool, theirs: bool| {
        let mut scenario = Scenario::new()
            .hand(P0, &[MINE_RAIDER])
            .mana(P0, ManaType::Red, 3);
        if mine {
            scenario = scenario.permanent(P0, mercenary());
        }
        if theirs {
            scenario = scenario.permanent(P1, mercenary());
        }
        let s = scenario.build();
        let s = cast(&s, P0, &MINE_RAIDER, vec![], Payment::from_pool());
        let s = resolve_top(&s);
        assert!(s.find_on_battlefield(P0, &MINE_RAIDER).is_some());
        let s = if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        };
        s.find_on_battlefield_named(P0, "Treasure Token").is_some()
    };
    assert!(run(true, false), "another outlaw");
    assert!(
        !run(false, false),
        "it is an outlaw itself, but not another"
    );
    assert!(!run(false, true), "the opponent's outlaw doesn't count");
}

fn red(n: u32) -> Scenario {
    Scenario::new().mana(P0, ManaType::Red, n)
}

/// A 1/1 red Mercenary token (an outlaw).
fn mercenary() -> CardDefinition {
    mtg_engine::cards::tokens::token(&mtg_engine::cards::token_ids::MERCENARY).unwrap()
}

fn targets_rejected(s: &GameState, who: PlayerId, targets: Vec<Target>) -> bool {
    apply(
        s,
        GameAction::ChooseTargets {
            player: who,
            targets,
        },
        &ApplyFlags::NONE,
    )
    .is_err()
}

/// How many permanents named `name` the player controls.
fn named_count(s: &GameState, who: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == who && o.card.name == name)
        .count()
}

/// Scorching Shot: "Scorching Shot deals 5 damage to target creature."
#[test]
fn scorching_shot_deals_five_damage_to_a_creature() {
    let s = red(2)
        .hand(P0, &[SCORCHING_SHOT])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SCORCHING_SHOT,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err(),
        "a creature only"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &SCORCHING_SHOT,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

/// Thunder Salvo: "Thunder Salvo deals X damage to target creature, where X
/// is 2 plus the number of other spells you've cast this turn."
#[test]
fn thunder_salvo_counts_the_other_spells_cast_this_turn() {
    let run = |other_spells: usize| {
        let mut hand = vec![THUNDER_SALVO];
        hand.extend(vec![SHOCK; other_spells]);
        let s = red(2 + other_spells as u32)
            .hand(P0, &hand)
            .battlefield(P1, &[HILL_GIANT])
            .build();
        let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
        let mut s = s;
        for _ in 0..other_spells {
            s = resolve_top(&cast(
                &s,
                P0,
                &SHOCK,
                vec![Target::Player(P1)],
                Payment::from_pool(),
            ));
        }
        let s = resolve_top(&cast(
            &s,
            P0,
            &THUNDER_SALVO,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        ));
        s.find_on_battlefield(P1, &HILL_GIANT).is_none()
    };
    assert!(!run(0), "2 damage doesn't kill a 3/3");
    assert!(run(1), "2 plus one other spell is 3");
}

/// Thunder Salvo copied (Lithoform Engine): the copy wasn't cast (707.10),
/// so the original Thunder Salvo is one of its "other spells": 3 damage.
#[test]
fn a_copy_of_thunder_salvo_counts_the_original() {
    let s = red(2)
        .battlefield(P0, &[LITHOFORM_ENGINE])
        .mana(P0, ManaType::Colorless, 3)
        .hand(P0, &[THUNDER_SALVO])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let engine = s.find_on_battlefield(P0, &LITHOFORM_ENGINE).unwrap();
    let s = cast(
        &s,
        P0,
        &THUNDER_SALVO,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    );
    let spell = spell_at(&s, 0);
    let s = activate(
        &s,
        P0,
        engine,
        1,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    assert_eq!(s.stack.len(), 2, "the copy and the original");
    let s = resolve_top(&s);
    assert!(
        s.find_in_graveyard(P1, &HILL_GIANT).is_some(),
        "the copy deals 2 plus 1"
    );
}

/// Trick Shot: "Trick Shot deals 6 damage to target creature and 2 damage to
/// up to one other target creature token."
#[test]
fn trick_shot_hits_a_creature_and_another_creature_token() {
    let position = || {
        red(5)
            .hand(P0, &[TRICK_SHOT])
            .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
            .permanent(P1, mercenary())
            .build()
    };
    let s = position();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let token = s.find_on_battlefield_named(P1, "Mercenary Token").unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &TRICK_SHOT,
            vec![Target::Object(angel), Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err(),
        "the second target is a token"
    );
    assert!(
        try_cast(
            &s,
            P0,
            &TRICK_SHOT,
            vec![Target::Object(token), Target::Object(token)],
            Payment::from_pool()
        )
        .is_err(),
        "the second target is another creature"
    );
    let both = resolve_top(&cast(
        &s,
        P0,
        &TRICK_SHOT,
        vec![Target::Object(angel), Target::Object(token)],
        Payment::from_pool(),
    ));
    assert!(both.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(
        both.find_on_battlefield_named(P1, "Mercenary Token")
            .is_none()
    );
    assert!(both.find_on_battlefield(P1, &BEAR_CUB).is_some());
    // The second target is optional.
    let one = resolve_top(&cast(
        &s,
        P0,
        &TRICK_SHOT,
        vec![Target::Object(angel), Target::Unchosen],
        Payment::from_pool(),
    ));
    assert!(one.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(
        one.find_on_battlefield_named(P1, "Mercenary Token")
            .is_some()
    );
}

/// Hell to Pay: "Hell to Pay deals X damage to target creature. Create a
/// number of tapped Treasure tokens equal to the amount of excess damage
/// dealt to that creature this way."
#[test]
fn hell_to_pay_makes_a_treasure_for_each_excess_damage() {
    let run = |x: u32| {
        let s = red(1 + x)
            .hand(P0, &[HELL_TO_PAY])
            .battlefield(P1, &[BEAR_CUB])
            .build();
        let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
        let s = resolve_top(&cast_x(
            &s,
            P0,
            &HELL_TO_PAY,
            vec![Target::Object(cub)],
            x,
            Payment::from_pool(),
        ));
        let treasures: Vec<_> = s
            .permanents()
            .filter(|o| o.controller == P0 && o.card.name == "Treasure Token")
            .collect();
        (
            s.find_in_graveyard(P1, &BEAR_CUB).is_some(),
            treasures.len(),
            treasures.iter().all(|t| t.tapped),
        )
    };
    assert_eq!(run(1), (false, 0, true), "1 damage doesn't kill a 2/2");
    assert_eq!(run(2), (true, 0, true), "exactly lethal: no excess");
    assert_eq!(run(5), (true, 3, true), "3 excess: three tapped Treasures");
}

/// Hell to Pay's excess is of the damage actually dealt (rule 120.10): with
/// Furnace of Rath doubling it, X = 2 deals 4 to the 2/2 Bear Cub, 2 excess.
#[test]
fn hell_to_pay_counts_the_damage_as_modified() {
    let s = red(3)
        .hand(P0, &[HELL_TO_PAY])
        .battlefield(P0, &[FURNACE_OF_RATH])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &HELL_TO_PAY,
        vec![Target::Object(cub)],
        2,
        Payment::from_pool(),
    ));
    let treasures = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Treasure Token")
        .count();
    assert_eq!(treasures, 2);
}

/// Brimstone Roundup: "Whenever you cast your second spell each turn, create
/// a 1/1 red Mercenary creature token ..."
#[test]
fn brimstone_roundup_triggers_on_the_second_spell_only() {
    let s = red(3)
        .battlefield(P0, &[BRIMSTONE_ROUNDUP])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .build();
    let bolt = |s: &GameState| {
        cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
    };
    let s = bolt(&s);
    assert_eq!(s.stack.len(), 1, "first spell: no trigger");
    let s = resolve_top(&s);
    let s = bolt(&s);
    assert_eq!(s.stack.len(), 2, "second spell: the trigger is above it");
    let s = resolve_top(&s);
    assert_eq!(named_count(&s, P0, "Mercenary Token"), 1);
    let s = resolve_top(&s);
    let s = bolt(&s);
    assert_eq!(s.stack.len(), 1, "third spell: no trigger");
}

/// Cunning Coyote: "Haste. When this creature enters, another target creature
/// you control gets +1/+1 and gains haste until end of turn."
#[test]
fn cunning_coyote_pumps_another_creature_and_gives_it_haste() {
    let s = red(2)
        .hand(P0, &[CUNNING_COYOTE])
        .battlefield(P0, &[BEAR_CUB, HILL_GIANT])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &CUNNING_COYOTE, vec![], Payment::from_pool()));
    let coyote = s.find_on_battlefield(P0, &CUNNING_COYOTE).unwrap();
    assert!(s.has_keyword(coyote, Keyword::Haste));
    assert!(
        targets_rejected(&s, P0, vec![Target::Object(coyote)]),
        "another"
    );
    assert!(
        targets_rejected(&s, P0, vec![Target::Object(theirs)]),
        "you control"
    );
    let s = choose_targets(&s, P0, vec![Target::Object(cub)]);
    let s = resolve_top(&s);
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(3), Some(3)));
    assert!(s.has_keyword(cub, Keyword::Haste));
}

/// Deadeye Duelist: "Reach. {1}, {T}: This creature deals 1 damage to target
/// opponent."
#[test]
fn deadeye_duelist_pings_an_opponent() {
    let s = red(1).battlefield(P0, &[DEADEYE_DUELIST]).build();
    let duelist = s.find_on_battlefield(P0, &DEADEYE_DUELIST).unwrap();
    assert!(s.has_keyword(duelist, Keyword::Reach));
    let i = ability_index(&s, duelist, "1 damage to target opponent");
    assert!(
        activate(
            &s,
            P0,
            duelist,
            i,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err(),
        "opponents only"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            duelist,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 19);
    assert!(s.object(duelist).unwrap().tapped);
}

/// Demonic Ruckus: "Enchant creature. Enchanted creature gets +1/+1 and has
/// menace and trample. When this Aura is put into a graveyard from the
/// battlefield, draw a card."
#[test]
fn demonic_ruckus_buffs_and_draws_when_it_goes_to_the_graveyard() {
    let s = red(3)
        .hand(P0, &[DEMONIC_RUCKUS, LIGHTNING_BOLT])
        .battlefield(P0, &[BEAR_CUB])
        .library(P0, &[FOREST, FOREST])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEMONIC_RUCKUS,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(3), Some(3)));
    assert!(s.has_keyword(cub, Keyword::Menace));
    assert!(s.has_keyword(cub, Keyword::Trample));
    // Bolt the enchanted creature: the Aura goes to the graveyard.
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &DEMONIC_RUCKUS).is_some());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1, "drew a card");
}

/// Discerning Peddler: "When this creature enters, you may discard a card. If
/// you do, draw a card."
#[test]
fn discerning_peddler_loots_only_if_you_discard() {
    let run = |discard: bool| {
        let s = red(2)
            .hand(P0, &[DISCERNING_PEDDLER, FOREST])
            .library(P0, &[ISLAND, ISLAND])
            .build();
        let forest = s.find_in_hand(P0, &FOREST).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &DISCERNING_PEDDLER,
            vec![],
            Payment::from_pool(),
        ));
        let s = resolve_top(&s);
        let s = choose(&s, P0, if discard { vec![forest] } else { vec![] });
        (
            s.find_in_graveyard(P0, &FOREST).is_some(),
            s.find_in_hand(P0, &ISLAND).is_some(),
        )
    };
    assert_eq!(run(true), (true, true));
    assert_eq!(run(false), (false, false));
}

/// Ferocification: "At the beginning of combat on your turn, choose one — •
/// Target creature you control gets +2/+0 until end of turn. • Target
/// creature you control gains menace and haste until end of turn."
#[test]
fn ferocification_pumps_or_grants_menace_and_haste() {
    let run = |mode: usize| {
        let s = Scenario::new()
            .battlefield(P0, &[FEROCIFICATION, BEAR_CUB])
            .build();
        let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::TriggerMode { .. }))
        });
        let s = option(&s, P0, mode);
        let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
            choose_targets(&s, P0, vec![Target::Object(cub)])
        } else {
            s
        };
        let s = resolve_top(&s);
        (
            s.power(cub),
            s.has_keyword(cub, Keyword::Menace),
            s.has_keyword(cub, Keyword::Haste),
        )
    };
    assert_eq!(run(0), (Some(4), false, false));
    assert_eq!(run(1), (Some(2), true, true));
}

/// Hellspur Brute: "Affinity for outlaws. Trample."
#[test]
fn hellspur_brute_costs_less_for_each_outlaw() {
    let costs = |outlaws: usize| {
        let mut s = Scenario::new().hand(P0, &[HELLSPUR_BRUTE]);
        for _ in 0..outlaws {
            s = s.permanent(P0, mercenary());
        }
        let s = s.mana(P0, ManaType::Red, 5 - outlaws as u32).build();
        try_cast(&s, P0, &HELLSPUR_BRUTE, vec![], Payment::from_pool()).is_ok()
    };
    assert!(costs(0), "{{4}}{{R}}");
    assert!(costs(2), "{{2}}{{R}} with two outlaws");
    // Another player's outlaws don't count.
    let s = Scenario::new()
        .hand(P0, &[HELLSPUR_BRUTE])
        .permanent(P1, mercenary())
        .mana(P0, ManaType::Red, 4)
        .build();
    assert!(try_cast(&s, P0, &HELLSPUR_BRUTE, vec![], Payment::from_pool()).is_err());
}

/// Hellspur Posse Boss: "Other outlaws you control have haste. When this
/// creature enters, create two 1/1 red Mercenary creature tokens ..."
#[test]
fn hellspur_posse_boss_makes_two_mercenaries_with_haste() {
    let s = red(4)
        .hand(P0, &[HELLSPUR_POSSE_BOSS])
        .battlefield(P0, &[BEAR_CUB])
        .permanent(P1, mercenary())
        .build();
    let theirs = s.find_on_battlefield_named(P1, "Mercenary Token").unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HELLSPUR_POSSE_BOSS,
        vec![],
        Payment::from_pool(),
    ));
    let boss = s.find_on_battlefield(P0, &HELLSPUR_POSSE_BOSS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&s);
    assert_eq!(named_count(&s, P0, "Mercenary Token"), 2);
    let mercenaries: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Mercenary Token")
        .map(|o| o.id)
        .collect();
    for m in mercenaries {
        assert!(s.has_keyword(m, Keyword::Haste), "other outlaws have haste");
    }
    assert!(!s.has_keyword(boss, Keyword::Haste), "not itself");
    assert!(!s.has_keyword(cub, Keyword::Haste), "not a non-outlaw");
    assert!(!s.has_keyword(theirs, Keyword::Haste), "not the opponent's");
}

/// Highway Robbery: "You may discard a card or sacrifice a land. If you do,
/// draw two cards."
#[test]
fn highway_robbery_discards_a_card_or_sacrifices_a_land() {
    let position = || {
        red(2)
            .hand(P0, &[HIGHWAY_ROBBERY, BEAR_CUB])
            .battlefield(P0, &[FOREST])
            .library(P0, &[ISLAND, ISLAND, ISLAND])
            .build()
    };
    let s = position();
    let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    // Discard.
    let d = resolve_top(&cast(
        &s,
        P0,
        &HIGHWAY_ROBBERY,
        vec![],
        Payment::from_pool(),
    ));
    let d = choose(&d, P0, vec![cub]);
    assert!(d.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(d.find_on_battlefield(P0, &FOREST).is_some());
    assert_eq!(d.player(P0).hand.len(), 2);
    // Sacrifice a land.
    let l = resolve_top(&cast(
        &s,
        P0,
        &HIGHWAY_ROBBERY,
        vec![],
        Payment::from_pool(),
    ));
    let l = choose(&l, P0, vec![forest]);
    assert!(l.find_in_graveyard(P0, &FOREST).is_some());
    assert!(l.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!(l.player(P0).hand.len(), 3);
    // Neither.
    let n = resolve_top(&cast(
        &s,
        P0,
        &HIGHWAY_ROBBERY,
        vec![],
        Payment::from_pool(),
    ));
    let n = choose(&n, P0, vec![]);
    assert_eq!(n.player(P0).hand.len(), 1, "no draw");
    assert!(n.find_on_battlefield(P0, &FOREST).is_some());
}

/// Iron-Fist Pulverizer: "Reach. Whenever you cast your second spell each
/// turn, this creature deals 2 damage to target opponent. Scry 1."
#[test]
fn iron_fist_pulverizer_triggers_on_the_second_spell() {
    let s = red(3)
        .battlefield(P0, &[IRON_FIST_PULVERIZER])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .library(P0, &[FOREST, ISLAND])
        .build();
    let bolt = |s: &GameState| {
        cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
    };
    let s = bolt(&s);
    assert_eq!(s.stack.len(), 1, "first spell: no trigger");
    let s = resolve_top(&s);
    let s = bolt(&s);
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 20 - 3 - 2, "the first bolt and 2 damage");
    assert!(
        matches!(s.pending, Some(Decision::EffectChoice { .. })),
        "scry 1"
    );
}

/// Outlaws' Fury: "Creatures you control get +2/+0 until end of turn. If you
/// control an outlaw, exile the top card of your library. Until the end of
/// your next turn, you may play that card."
#[test]
fn outlaws_fury_pumps_and_exiles_a_card_only_with_an_outlaw() {
    let run = |outlaw: bool| {
        let s = red(3)
            .hand(P0, &[OUTLAWS_FURY])
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[BEAR_CUB]);
        let s = if outlaw {
            s.permanent(P0, mercenary())
        } else {
            s
        };
        let s = s.library(P0, &[HILL_GIANT, FOREST]).build();
        let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
        let s = resolve_top(&cast(&s, P0, &OUTLAWS_FURY, vec![], Payment::from_pool()));
        assert_eq!(s.power(cub), Some(4));
        assert_eq!(s.power(theirs), Some(2), "only my creatures");
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Hill Giant")
    };
    assert!(run(true), "an outlaw: the top card is exiled");
    assert!(!run(false), "no outlaw: nothing exiled");
}

/// Prickly Pair: "When this creature enters, create a 1/1 red Mercenary
/// creature token ..."
#[test]
fn prickly_pair_makes_a_mercenary() {
    let s = red(3).hand(P0, &[PRICKLY_PAIR]).build();
    let s = resolve_top(&cast(&s, P0, &PRICKLY_PAIR, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &PRICKLY_PAIR).is_some());
    assert_eq!(named_count(&s, P0, "Mercenary Token"), 1);
}

/// Quick Draw: "Target creature you control gets +1/+1 and gains first strike
/// until end of turn. Creatures target opponent controls lose first strike
/// and double strike until end of turn."
#[test]
fn quick_draw_grants_first_strike_and_removes_theirs() {
    let s = red(1)
        .hand(P0, &[QUICK_DRAW])
        .battlefield(P0, &[BEAR_CUB, SERRA_ANGEL, BOLDWYR_AGGRESSOR])
        .battlefield(P1, &[RECKLESS_LACKEY, BOLDWYR_AGGRESSOR])
        .build();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let my_striker = s.find_on_battlefield(P0, &BOLDWYR_AGGRESSOR).unwrap();
    let lackey = s.find_on_battlefield(P1, &RECKLESS_LACKEY).unwrap();
    let striker = s.find_on_battlefield(P1, &BOLDWYR_AGGRESSOR).unwrap();
    assert!(s.has_keyword(lackey, Keyword::FirstStrike));
    assert!(s.has_keyword(striker, Keyword::DoubleStrike));
    assert!(
        try_cast(
            &s,
            P0,
            &QUICK_DRAW,
            vec![Target::Object(lackey), Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err(),
        "a creature you control"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &QUICK_DRAW,
        vec![Target::Object(mine), Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(mine), s.toughness(mine)), (Some(3), Some(3)));
    assert!(s.has_keyword(mine, Keyword::FirstStrike));
    assert!(!s.has_keyword(lackey, Keyword::FirstStrike));
    assert!(!s.has_keyword(striker, Keyword::DoubleStrike));
    assert!(
        s.has_keyword(my_striker, Keyword::DoubleStrike),
        "my own creatures keep theirs"
    );
}

/// Reckless Lackey: "First strike, haste. {2}{R}, Sacrifice this creature:
/// Draw a card and create a Treasure token."
#[test]
fn reckless_lackey_sacrifices_for_a_card_and_a_treasure() {
    let s = red(3)
        .battlefield(P0, &[RECKLESS_LACKEY])
        .library(P0, &[FOREST])
        .build();
    let lackey = s.find_on_battlefield(P0, &RECKLESS_LACKEY).unwrap();
    assert!(s.has_keyword(lackey, Keyword::FirstStrike));
    assert!(s.has_keyword(lackey, Keyword::Haste));
    let i = ability_index(&s, lackey, "Draw a card and create a Treasure");
    let s = resolve_top(&activate(&s, P0, lackey, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &RECKLESS_LACKEY).is_some());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(named_count(&s, P0, "Treasure Token"), 1);
}

/// Rodeo Pyromancers: "Whenever you cast your first spell each turn, add
/// {R}{R}."
#[test]
fn rodeo_pyromancers_adds_mana_for_the_first_spell_only() {
    let s = red(2)
        .battlefield(P0, &[RODEO_PYROMANCERS])
        .hand(P0, &[SHOCK, SHOCK])
        .build();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "the trigger is above the spell");
    let s = resolve_top(&s);
    assert_eq!(
        s.player(P0).mana_pool.get(ManaType::Red),
        3,
        "RR for one R spent"
    );
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "the second spell and the first Shock");
}

/// Stingerback Terror: "Flying, trample. This creature gets -1/-1 for each
/// card in your hand."
#[test]
fn stingerback_terror_shrinks_for_each_card_in_hand() {
    let run = |hand: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[STINGERBACK_TERROR])
            .hand(P0, hand)
            .hand(P1, &[FOREST, FOREST])
            .build();
        let terror = s.find_on_battlefield(P0, &STINGERBACK_TERROR).unwrap();
        (s.power(terror), s.toughness(terror))
    };
    assert_eq!(run(&[]), (Some(7), Some(7)));
    assert_eq!(run(&[FOREST, ISLAND, FOREST]), (Some(4), Some(4)));
}

/// Taps `with` to pay the saddle cost of `mount` and resolves the ability.
fn saddle(s: &GameState, mount: ObjectId, with: &[ObjectId]) -> GameState {
    let i = ability_index(s, mount, "Saddle");
    let s = resolve_top(
        &activate(
            s,
            P0,
            mount,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(with.to_vec())],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(s.object(mount).unwrap().saddled);
    s
}

/// Advances to the declaration of attackers and attacks with `attackers`.
fn attack_with(s: &GameState, attackers: &[ObjectId]) -> GameState {
    let s = advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    attack(&s, P0, attackers, P1)
}

/// Quilled Charger: "Whenever this creature attacks while saddled, it gets
/// +1/+2 and gains menace until end of turn. Saddle 2."
#[test]
fn quilled_charger_grows_only_when_it_attacks_saddled() {
    let position = || {
        Scenario::new()
            .battlefield(P0, &[QUILLED_CHARGER, BEAR_CUB])
            .build()
    };
    let s = position();
    let charger = s.find_on_battlefield(P0, &QUILLED_CHARGER).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = saddle(&s, charger, &[cub]);
    let s = attack_with(&s, &[charger]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!((s.power(charger), s.toughness(charger)), (Some(5), Some(5)));
    assert!(s.has_keyword(charger, Keyword::Menace));
    // Not saddled: no trigger.
    let s = position();
    let s = attack_with(&s, &[charger]);
    assert!(s.stack.is_empty());
    assert_eq!((s.power(charger), s.toughness(charger)), (Some(4), Some(3)));
}

/// Gila Courser: "Whenever this creature attacks while saddled, exile the top
/// card of your library. Until the end of your next turn, you may play that
/// card."
#[test]
fn gila_courser_exiles_the_top_card_when_it_attacks_saddled() {
    let position = || {
        Scenario::new()
            .battlefield(P0, &[GILA_COURSER, BEAR_CUB, MOUNTAIN])
            .library(P0, &[LIGHTNING_BOLT, ISLAND])
            .build()
    };
    let s = position();
    let courser = s.find_on_battlefield(P0, &GILA_COURSER).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let mountains: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Mountain")
        .map(|o| o.id)
        .collect();
    let s = saddle(&s, courser, &[cub]);
    let s = resolve_top(&attack_with(&s, &[courser]));
    let top = exiled(&s, &LIGHTNING_BOLT);
    assert_eq!(s.player(P0).library.len(), 1);
    let s = cast_from(
        &s,
        P0,
        top,
        vec![Target::Player(P1)],
        Payment::tap(&mountains),
    )
    .unwrap();
    assert_eq!(s.stack.len(), 1, "the exiled card is cast");
    // Not saddled: nothing is exiled.
    let s = attack_with(&position(), &[courser]);
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Irascible Wolverine: "When this creature enters, exile the top card of your
/// library. Until end of turn, you may play that card."
#[test]
fn irascible_wolverine_lets_you_play_the_exiled_card_this_turn() {
    let s = red(3)
        .hand(P0, &[IRASCIBLE_WOLVERINE])
        .library(P0, &[BEAR_CUB, ISLAND])
        .battlefield(P0, &[FOREST, FOREST])
        .build();
    let forests: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Forest")
        .map(|o| o.id)
        .collect();
    let s = resolve_top(&cast(
        &s,
        P0,
        &IRASCIBLE_WOLVERINE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).library.len(), 1);
    let top = exiled(&s, &BEAR_CUB);
    let s = resolve_top(&cast_from(&s, P0, top, vec![], Payment::tap(&forests)).unwrap());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// Magebane Lizard: "Whenever a player casts a noncreature spell, this
/// creature deals damage to that player equal to the number of noncreature
/// spells they've cast this turn."
#[test]
fn magebane_lizard_damages_the_caster_by_their_spell_count() {
    // My spells hurt me: 1, then 2.
    let s = red(2)
        .battlefield(P1, &[MAGEBANE_LIZARD])
        .hand(P0, &[SHOCK, SHOCK, BEAR_CUB])
        .build();
    let shock = |s: &GameState| {
        cast(
            s,
            P0,
            &SHOCK,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
    };
    let s = resolve_top(&shock(&s));
    assert_eq!(s.player(P0).life, 19, "one noncreature spell");
    let s = resolve_top(&s);
    let s = resolve_top(&shock(&s));
    assert_eq!(s.player(P0).life, 19 - 2, "two noncreature spells");
    assert_eq!(
        s.player(P1).life,
        20 - 2,
        "the Lizard only hurts the caster"
    );
    // The opponent casting one hurts them, whatever I've cast.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[MAGEBANE_LIZARD])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19, "damage to the caster");
    assert_eq!(s.player(P0).life, 20, "not to the Lizard's controller");
    // A creature spell doesn't trigger it.
    let s = Scenario::new()
        .battlefield(P1, &[MAGEBANE_LIZARD])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
}

/// Scalestorm Summoner: "Whenever this creature attacks, create a 3/1 red
/// Dinosaur creature token if you control a creature with power 4 or greater."
#[test]
fn scalestorm_summoner_makes_a_dinosaur_only_with_a_big_creature() {
    let run = |big: OracleId| {
        let s = Scenario::new()
            .battlefield(P0, &[SCALESTORM_SUMMONER, big])
            .build();
        let summoner = s.find_on_battlefield(P0, &SCALESTORM_SUMMONER).unwrap();
        let s = resolve_top(&attack_with(&s, &[summoner]));
        named_count(&s, P0, "Dinosaur Token")
    };
    assert_eq!(run(SERRA_ANGEL), 1, "power 4");
    assert_eq!(run(HILL_GIANT), 0, "power 3");
    // The opponent's big creature doesn't count.
    let s = Scenario::new()
        .battlefield(P0, &[SCALESTORM_SUMMONER])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let summoner = s.find_on_battlefield(P0, &SCALESTORM_SUMMONER).unwrap();
    let s = resolve_top(&attack_with(&s, &[summoner]));
    assert_eq!(named_count(&s, P0, "Dinosaur Token"), 0);
}

/// Resilient Roadrunner: "Haste, protection from Coyotes. {3}: This creature
/// can't be blocked this turn except by creatures with haste."
#[test]
fn resilient_roadrunner_evades_non_haste_blockers_and_coyotes() {
    let position = || {
        Scenario::new()
            .battlefield(P0, &[RESILIENT_ROADRUNNER])
            .battlefield(P1, &[BEAR_CUB, RECKLESS_LACKEY, CUNNING_COYOTE])
            .mana(P0, ManaType::Colorless, 3)
            .build()
    };
    let blocked_by = |s: &GameState, who: &OracleId| {
        let runner = s.find_on_battlefield(P0, &RESILIENT_ROADRUNNER).unwrap();
        let blocker = s.find_on_battlefield(P1, who).unwrap();
        apply(
            s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: runner,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_ok()
    };
    let to_blockers = |s: &GameState| {
        let runner = s.find_on_battlefield(P0, &RESILIENT_ROADRUNNER).unwrap();
        let s = attack_with(s, &[runner]);
        advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        })
    };
    // Before the ability: any creature but a Coyote may block.
    let s = to_blockers(&position());
    assert!(blocked_by(&s, &BEAR_CUB));
    assert!(blocked_by(&s, &RECKLESS_LACKEY));
    assert!(!blocked_by(&s, &CUNNING_COYOTE), "protection from Coyotes");
    // After it: only creatures with haste, and still no Coyote.
    let s = position();
    let runner = s.find_on_battlefield(P0, &RESILIENT_ROADRUNNER).unwrap();
    let i = ability_index(&s, runner, "can't be blocked this turn");
    let s = resolve_top(&activate(&s, P0, runner, i, vec![], Payment::from_pool()).unwrap());
    let s = to_blockers(&s);
    assert!(!blocked_by(&s, &BEAR_CUB), "no haste");
    assert!(blocked_by(&s, &RECKLESS_LACKEY), "haste");
    assert!(
        !blocked_by(&s, &CUNNING_COYOTE),
        "a Coyote, even with haste"
    );
}

/// Calamity, Galloping Inferno: "Haste. Whenever Calamity attacks while
/// saddled, choose a nonlegendary creature that saddled it this turn and
/// create a tapped and attacking token that's a copy of it. Sacrifice that
/// token at the beginning of the next end step. Repeat this process once.
/// Saddle 1."
#[test]
fn calamity_copies_a_saddler_twice_and_sacrifices_the_tokens() {
    let s = Scenario::new()
        .battlefield(P0, &[CALAMITY_GALLOPING_INFERNO, HILL_GIANT])
        .unknown_library(P1, 5)
        .build();
    let calamity = s
        .find_on_battlefield(P0, &CALAMITY_GALLOPING_INFERNO)
        .unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = saddle(&s, calamity, &[giant]);
    let s = resolve_top(&attack_with(&s, &[calamity]));
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert_eq!(named_count(&s, P0, "Hill Giant"), 3, "two token copies");
    let tokens: Vec<_> = s
        .permanents()
        .filter(|o| o.card.name == "Hill Giant" && o.card.is_token)
        .collect();
    assert_eq!(tokens.len(), 2);
    assert!(tokens.iter().all(|t| t.tapped && t.is_attacking()));
    // At the next end step both tokens are sacrificed.
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(named_count(&s, P0, "Hill Giant"), 1);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
}

#[test]
fn calamity_does_not_copy_a_legendary_saddler() {
    let s = Scenario::new()
        .battlefield(P0, &[CALAMITY_GALLOPING_INFERNO, TINYBONES_THE_PICKPOCKET])
        .build();
    let calamity = s
        .find_on_battlefield(P0, &CALAMITY_GALLOPING_INFERNO)
        .unwrap();
    let tinybones = s
        .find_on_battlefield(P0, &TINYBONES_THE_PICKPOCKET)
        .unwrap();
    let s = saddle(&s, calamity, &[tinybones]);
    let s = resolve_top(&attack_with(&s, &[calamity]));
    assert_eq!(named_count(&s, P0, "Tinybones, the Pickpocket"), 1);
}

fn treasure() -> CardDefinition {
    mtg_engine::cards::tokens::token(&mtg_engine::cards::token_ids::TREASURE).unwrap()
}

/// Magda, the Hoardmaster: "Whenever you commit a crime, create a tapped
/// Treasure token. This ability triggers only once each turn. Sacrifice three
/// Treasures: Create a 4/4 red Scorpion Dragon creature token with flying and
/// haste. Activate only as a sorcery."
#[test]
fn magda_makes_a_tapped_treasure_once_each_turn_on_a_crime() {
    let s = red(2)
        .battlefield(P0, &[MAGDA_THE_HOARDMASTER])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .build();
    let bolt = |s: &GameState, target: Target| {
        cast(s, P0, &LIGHTNING_BOLT, vec![target], Payment::from_pool())
    };
    // Targeting yourself isn't a crime.
    let own = bolt(&s, Target::Player(P0));
    assert_eq!(own.stack.len(), 1);
    let s = resolve_top(&resolve_top(&bolt(&s, Target::Player(P1))));
    let made: Vec<_> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Treasure Token")
        .collect();
    assert_eq!(made.len(), 1);
    assert!(made[0].tapped);
    let s = bolt(&s, Target::Player(P1));
    assert_eq!(s.stack.len(), 1, "only once each turn");
}

#[test]
fn magda_sacrifices_three_treasures_for_a_scorpion_dragon() {
    let position = |n: usize| {
        let mut s = Scenario::new().battlefield(P0, &[MAGDA_THE_HOARDMASTER]);
        for _ in 0..n {
            s = s.permanent(P0, treasure());
        }
        s.build()
    };
    let s = position(3);
    let magda = s.find_on_battlefield(P0, &MAGDA_THE_HOARDMASTER).unwrap();
    let treasures: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Treasure Token")
        .map(|o| o.id)
        .collect();
    let i = ability_index(&s, magda, "Scorpion Dragon");
    let payment = |ids: &[ObjectId]| Payment {
        additional: ids
            .iter()
            .map(|id| AdditionalCost::Sacrifice(*id))
            .collect(),
        ..Payment::from_pool()
    };
    assert!(
        activate(&s, P0, magda, i, vec![], payment(&treasures[..2])).is_err(),
        "three Treasures"
    );
    let s = resolve_top(&activate(&s, P0, magda, i, vec![], payment(&treasures)).unwrap());
    assert_eq!(named_count(&s, P0, "Treasure Token"), 0);
    let dragon = s
        .find_on_battlefield_named(P0, "Scorpion Dragon Token")
        .unwrap();
    assert_eq!((s.power(dragon), s.toughness(dragon)), (Some(4), Some(4)));
    assert!(s.has_keyword(dragon, Keyword::Flying));
    assert!(s.has_keyword(dragon, Keyword::Haste));
    // Only as a sorcery.
    let s = position(3);
    let magda = s.find_on_battlefield(P0, &MAGDA_THE_HOARDMASTER).unwrap();
    let treasures: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Treasure Token")
        .map(|o| o.id)
        .collect();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && s.priority.is_some()
    });
    assert!(activate(&s, P0, magda, i, vec![], payment(&treasures)).is_err());
}

/// Take for a Ride: "Take for a Ride has flash as long as you've committed a
/// crime this turn. Gain control of target creature until end of turn. Untap
/// that creature. It gains haste until end of turn."
#[test]
fn take_for_a_ride_steals_a_creature_and_has_flash_after_a_crime() {
    let position = || {
        Scenario::new()
            .step(Step::BeginningOfCombat)
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[TAKE_FOR_A_RIDE, LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 4)
            .build()
    };
    let s = position();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    // No crime yet: a sorcery, so not at the beginning of combat.
    assert!(
        try_cast(
            &s,
            P0,
            &TAKE_FOR_A_RIDE,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err()
    );
    // After a crime (Bolt at the opponent), it has flash.
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &TAKE_FOR_A_RIDE,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(cub, Keyword::Haste));
    assert!(!s.object(cub).unwrap().tapped);
}

fn treasures(s: &GameState, p: PlayerId) -> Vec<ObjectId> {
    s.battlefield
        .iter()
        .copied()
        .filter(|id| {
            let o = s.object(*id).unwrap();
            o.controller == p && o.card.name == "Treasure Token"
        })
        .collect()
}

/// Great Train Heist, all three modes during your declare blockers step
/// ({R} + {2}{R} + {2} + {R}): the attackers untap and there's an
/// additional combat phase, they get +1/+0 and first strike, and each
/// creature you control dealing combat damage to the chosen opponent this
/// turn makes a tapped Treasure.
#[test]
fn great_train_heist_all_modes_in_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P0, &[MOUNTAIN; 7])
        .hand(P0, &[GREAT_TRAIN_HEIST])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears, lions], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::DeclareBlockers && s.priority == Some(P0)
    });
    let card = s.find_in_hand(P0, &GREAT_TRAIN_HEIST).unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .modes(vec![0, 1, 2])
            .targets(vec![Target::Player(P1)])
            .payment(Payment::tap(&mountains))
            .build(),
    );
    assert_eq!(
        s.player(P0).mana_pool.total(),
        0,
        "{{R}}+{{2}}{{R}}+{{2}}+{{R}}"
    );
    let s = resolve_top(&s);
    assert!(!s.object(bears).unwrap().tapped, "untapped");
    assert_eq!(s.power(bears), Some(3));
    assert!(s.has_keyword(lions, Keyword::FirstStrike));
    // First-strike combat damage: 3 + 3 to the opponent, a Treasure each.
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 14);
    let t = treasures(&s, P0);
    assert_eq!(t.len(), 2);
    assert!(t.iter().all(|id| s.object(*id).unwrap().tapped));
    // Rule 500.8: another combat phase follows this one.
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert_eq!(s.turn.step, Step::DeclareAttackers);
}

/// Great Train Heist's first mode outside combat: creatures untap, but no
/// combat phase is added ("if it's your combat phase").
#[test]
fn great_train_heist_adds_no_combat_outside_combat() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[GREAT_TRAIN_HEIST])
        .mana(P0, ManaType::Red, 4)
        .build();
    let card = s.find_in_hand(P0, &GREAT_TRAIN_HEIST).unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .modes(vec![0])
            .payment(Payment::from_pool())
            .build(),
    );
    let s = resolve_top(&s);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(!s.object(bears).unwrap().tapped);
    assert_eq!(s.turn.extra_combat_ids.len(), 0);
}

/// Longhorn Sharpshooter: "When this card becomes plotted, it deals 2
/// damage to any target. Plot {3}{R}". Plotting it from hand triggers in
/// exile.
#[test]
fn longhorn_sharpshooter_deals_damage_as_it_becomes_plotted() {
    let s = Scenario::new()
        .hand(P0, &[LONGHORN_SHARPSHOOTER])
        .mana(P0, ManaType::Red, 4)
        .build();
    let card = s.find_in_hand(P0, &LONGHORN_SHARPSHOOTER).unwrap();
    let s = act(
        &s,
        GameAction::plot(P0, card)
            .payment(Payment::from_pool())
            .build(),
    );
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    let exiled = *s.exile.last().unwrap();
    assert_eq!(s.object(exiled).unwrap().card.name, "Longhorn Sharpshooter");
}

/// Longhorn Sharpshooter cast normally: no trigger (it never became
/// plotted).
#[test]
fn longhorn_sharpshooter_cast_from_hand_does_not_trigger() {
    let s = Scenario::new()
        .hand(P0, &[LONGHORN_SHARPSHOOTER])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = cast(&s, P0, &LONGHORN_SHARPSHOOTER, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert!(s.stack.is_empty() && s.pending.is_none());
    assert_eq!(s.player(P1).life, 20);
}

/// Casts a spree spell from P0's hand with the chosen modes (indices) and
/// the targets of those modes in order, paying from the pool.
fn spree_cast(
    s: &GameState,
    card: &OracleId,
    modes: Vec<usize>,
    targets: Vec<Target>,
) -> GameState {
    let id = s.find_in_hand(P0, card).unwrap();
    act(
        s,
        GameAction::cast(P0, id)
            .modes(modes)
            .targets(targets)
            .payment(Payment::from_pool())
            .build(),
    )
}

/// Whether casting the spree spell this way is refused.
fn spree_refused(s: &GameState, card: &OracleId, modes: Vec<usize>, targets: Vec<Target>) -> bool {
    let id = s.find_in_hand(P0, card).unwrap();
    apply(
        s,
        GameAction::cast(P0, id)
            .modes(modes)
            .targets(targets)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
    .is_err()
}

fn resolve_everything(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    s
}

fn is_on_battlefield(s: &GameState, id: ObjectId) -> bool {
    s.object(id).is_some_and(|o| o.zone == Zone::Battlefield)
}

/// Caught in the Crossfire: "2 damage to each outlaw creature" (first mode)
/// and "2 damage to each non-outlaw creature" (second mode). The outlaws (a
/// Mercenary token, a Homarid Mercenary) are damaged by the first mode, the
/// Grizzly Bears (not an outlaw) by the second.
#[test]
fn caught_in_the_crossfire_hits_outlaws_or_non_outlaws() {
    let build = || {
        Scenario::new()
            .permanent(
                P1,
                mtg_engine::cards::tokens::token(&mtg_engine::cards::token_ids::MERCENARY).unwrap(),
            )
            .battlefield(P1, &[GRIZZLY_BEARS, DEEPMUCK_DESPERADO])
            .battlefield(P0, &[SAVANNAH_LIONS])
            .hand(P0, &[CAUGHT_IN_THE_CROSSFIRE])
            .mana(P0, ManaType::Red, 4)
            .build()
    };
    // Outlaws only: the 1/1 token dies, the 2/4 survives, the bears and the
    // lions (not outlaws) are untouched.
    let s = build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let desperado = s.find_on_battlefield(P1, &DEEPMUCK_DESPERADO).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let merc = s.find_on_battlefield_named(P1, "Mercenary Token").unwrap();
    let s = resolve_top(&spree_cast(&s, &CAUGHT_IN_THE_CROSSFIRE, vec![0], vec![]));
    assert_eq!(s.player(P0).mana_pool.total(), 1, "{{R}}{{R}} + {{1}}");
    assert!(!is_on_battlefield(&s, merc));
    assert!(is_on_battlefield(&s, desperado));
    assert!(is_on_battlefield(&s, bears));
    assert!(is_on_battlefield(&s, lions));
    assert_eq!(s.object(desperado).unwrap().damage, 2);
    assert_eq!(s.object(bears).unwrap().damage, 0);
    // Non-outlaws only: the bears and the lions die, the outlaws live.
    let s = build();
    let s = resolve_top(&spree_cast(&s, &CAUGHT_IN_THE_CROSSFIRE, vec![1], vec![]));
    assert!(!is_on_battlefield(&s, bears));
    assert!(!is_on_battlefield(&s, lions));
    assert!(is_on_battlefield(&s, merc));
    assert_eq!(s.object(desperado).unwrap().damage, 0);
    // Both modes: everything takes 2.
    let s = build();
    let s = resolve_top(&spree_cast(
        &s,
        &CAUGHT_IN_THE_CROSSFIRE,
        vec![0, 1],
        vec![],
    ));
    assert_eq!(
        s.player(P0).mana_pool.total(),
        0,
        "{{R}}{{R}} + {{1}} + {{1}}"
    );
    assert_eq!(s.object(desperado).unwrap().damage, 2);
    assert!(!is_on_battlefield(&s, merc));
    assert!(!is_on_battlefield(&s, bears));
}

/// Explosive Derailment: "+ {2} — … deals 4 damage to target creature. +
/// {2} — Destroy target artifact." Both: {R} + {2} + {2}.
#[test]
fn explosive_derailment_damages_a_creature_and_destroys_an_artifact() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL, SOL_RING, GRIZZLY_BEARS])
        .hand(P0, &[EXPLOSIVE_DERAILMENT])
        .mana(P0, ManaType::Red, 5)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    // The artifact mode refuses a creature, the creature mode an artifact.
    assert!(spree_refused(
        &s,
        &EXPLOSIVE_DERAILMENT,
        vec![1],
        vec![Target::Object(bears)]
    ));
    assert!(spree_refused(
        &s,
        &EXPLOSIVE_DERAILMENT,
        vec![0],
        vec![Target::Object(ring)]
    ));
    let s = spree_cast(
        &s,
        &EXPLOSIVE_DERAILMENT,
        vec![0, 1],
        vec![Target::Object(angel), Target::Object(ring)],
    );
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    let s = resolve_top(&s);
    assert!(!is_on_battlefield(&s, angel), "4 damage kills a 4/4");
    assert!(!is_on_battlefield(&s, ring));
    assert!(is_on_battlefield(&s, bears));
}

fn cast_bolt_at_opponent(s: &GameState) -> GameState {
    cast(
        s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
}

/// Return the Favor: "+ {1} — Copy target instant spell, sorcery spell,
/// activated ability, or triggered ability. You may choose new targets for
/// the copy." Copying a bolt and aiming the copy at yourself.
#[test]
fn return_the_favor_copies_a_spell_with_new_targets() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, RETURN_THE_FAVOR])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = cast_bolt_at_opponent(&s);
    let bolt = s.stack[0].source_object();
    let s = spree_cast(&s, &RETURN_THE_FAVOR, vec![0], vec![Target::Object(bolt)]);
    assert_eq!(s.player(P0).mana_pool.total(), 0, "{{R}}{{R}} + {{1}}");
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Player(P0)]);
    assert_eq!(s.stack.len(), 2, "the bolt and its copy");
    let s = resolve_everything(&s);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 17);
}

/// Return the Favor copies an activated ability too (cycling: two cards are
/// drawn), but a creature spell isn't a legal target.
#[test]
fn return_the_favor_copies_an_activated_ability_but_not_a_creature_spell() {
    let s = Scenario::new()
        .hand(P0, &[LONELY_SANDBAR, RETURN_THE_FAVOR, GRIZZLY_BEARS])
        .library(P0, &[FOREST; 5])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Green, 2)
        .build();
    let sandbar = s.find_in_hand(P0, &LONELY_SANDBAR).unwrap();
    let cycling = ability_index(&s, sandbar, "ycling");
    let s = activate(&s, P0, sandbar, cycling, vec![], Payment::from_pool()).unwrap();
    let ability = s.stack.last().unwrap().ability_id.expect("an ability");
    let s = spree_cast(
        &s,
        &RETURN_THE_FAVOR,
        vec![0],
        vec![Target::Object(ability)],
    );
    let mut s = resolve_top(&s);
    if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
        s = choose_targets(&s, P0, vec![]);
    }
    let s = resolve_everything(&s);
    assert_eq!(s.player(P0).hand.len(), 3, "bears and the two drawn cards");
    // A creature spell isn't an instant or sorcery.
    let s = Scenario::new()
        .hand(P0, &[GRIZZLY_BEARS, RETURN_THE_FAVOR])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let bears = s.stack[0].source_object();
    assert!(spree_refused(
        &s,
        &RETURN_THE_FAVOR,
        vec![0],
        vec![Target::Object(bears)]
    ));
}

/// Return the Favor: "+ {1} — Change the target of target spell or ability
/// with a single target." The bolt aimed at the opponent is redirected.
#[test]
fn return_the_favor_changes_a_target() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, RETURN_THE_FAVOR])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = cast_bolt_at_opponent(&s);
    let bolt = s.stack[0].source_object();
    let s = spree_cast(&s, &RETURN_THE_FAVOR, vec![1], vec![Target::Object(bolt)]);
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Player(P0)]);
    let s = resolve_everything(&s);
    assert_eq!(s.player(P1).life, 20);
    assert_eq!(s.player(P0).life, 17);
}
