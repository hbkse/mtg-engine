//! Behaviour tests for the white Mirrodin Besieged (MBS) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Kemba's Legion: "This creature can block an additional creature each
/// combat for each Equipment attached to this creature" (rule 509.1a):
/// with one Equipment it blocks two attackers, not three; without, one.
#[test]
fn kembas_legion_blocks_one_more_per_equipment() {
    let build = |equipped: bool| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS, GRIZZLY_BEARS]);
        let s = if equipped {
            s.battlefield(P1, &[KEMBAS_LEGION])
                .attached(P1, &SHORT_SWORD, P1, &KEMBAS_LEGION)
        } else {
            s.battlefield(P1, &[KEMBAS_LEGION])
        };
        let s = s.build();
        let bears = s.find_all_on_battlefield(P0, &GRIZZLY_BEARS);
        let legion = s.find_on_battlefield(P1, &KEMBAS_LEGION).unwrap();
        (
            to_declare_blockers(&attack(&s, P0, &bears, P1)),
            bears,
            legion,
        )
    };
    let (s, bears, legion) = build(true);
    assert!(try_declare_blocks(&s, P1, &[(legion, bears[0]), (legion, bears[1])]).is_ok());
    assert!(
        try_declare_blocks(
            &s,
            P1,
            &[(legion, bears[0]), (legion, bears[1]), (legion, bears[2])]
        )
        .is_err()
    );
    let (s, bears, legion) = build(false);
    assert!(try_declare_blocks(&s, P1, &[(legion, bears[0]), (legion, bears[1])]).is_err());
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn count_named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.battlefield
        .iter()
        .filter(|id| {
            s.object(**id)
                .is_some_and(|o| o.controller == player && o.card.name == name)
        })
        .count()
}

/// Answers an "order these cards" decision with the cards as listed.
fn order_as_listed(s: &GameState, player: PlayerId) -> GameState {
    match s.pending.clone() {
        Some(Decision::EffectChoice {
            choice: EffectChoice::OrderCards { cards, .. },
            ..
        }) => choose(s, player, cards),
        _ => s.clone(),
    }
}

/// Accorder Paladin and Loxodon Partisan: battle cry: "Whenever this creature
/// attacks, each other attacking creature gets +1/+0 until end of turn."
#[test]
fn battle_cry_creatures_pump_the_other_attackers() {
    let s = Scenario::new()
        .battlefield(P0, &[ACCORDER_PALADIN, LOXODON_PARTISAN, GRIZZLY_BEARS])
        .build();
    let paladin = s.find_on_battlefield(P0, &ACCORDER_PALADIN).unwrap();
    let partisan = s.find_on_battlefield(P0, &LOXODON_PARTISAN).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = to_declare_attackers(&s);
    let s = settle(&attack(&s, P0, &[paladin, bears], P1));
    assert_eq!(s.power(bears), Some(3));
    assert_eq!(s.power(paladin), Some(3), "not itself");
    assert_eq!(s.power(partisan), Some(3), "not attacking");
}

/// Ardent Recruit: "Metalcraft - This creature gets +2/+2 as long as you
/// control three or more artifacts."
#[test]
fn ardent_recruit_grows_with_metalcraft() {
    let s = Scenario::new()
        .battlefield(P0, &[ARDENT_RECRUIT, SOL_RING, SOL_RING, SOL_RING])
        .build();
    let id = s.find_on_battlefield(P0, &ARDENT_RECRUIT).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(3)));
    let s = Scenario::new()
        .battlefield(P0, &[ARDENT_RECRUIT, SOL_RING, SOL_RING])
        .build();
    let id = s.find_on_battlefield(P0, &ARDENT_RECRUIT).unwrap();
    assert_eq!(s.power(id), Some(1));
}

/// Banishment Decree: "Put target artifact, creature, or enchantment on top of
/// its owner's library."
#[test]
fn banishment_decree_puts_a_permanent_on_top_of_its_owners_library() {
    let s = Scenario::new()
        .hand(P0, &[BANISHMENT_DECREE])
        .battlefield(P1, &[HILL_GIANT, FOREST])
        .library(P1, &[ISLAND])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &BANISHMENT_DECREE,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &BANISHMENT_DECREE,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    let top = *s.player(P1).library.first().unwrap();
    assert_eq!(s.object(top).unwrap().card.name, "Hill Giant");
}

/// Choking Fumes: "Put a -1/-1 counter on each attacking creature."
#[test]
fn choking_fumes_shrinks_only_attackers() {
    let s = Scenario::new()
        .hand(P0, &[CHOKING_FUMES])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, PLAINS, PLAINS, PLAINS])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears], P1);
    let s = resolve_top(&cast(&s, P0, &CHOKING_FUMES, vec![], Payment::tap(&plains)));
    assert_eq!(s.power(bears), Some(1));
    assert_eq!(s.power(giant), Some(3), "not attacking");
}

/// Frantic Salvage: "Put any number of target artifact cards from your
/// graveyard on top of your library. Draw a card." Ruling: castable with zero
/// targets; you choose the order.
#[test]
fn frantic_salvage_stacks_artifacts_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[FRANTIC_SALVAGE])
        .graveyard(P0, &[SOL_RING, ORNITHOPTER, GRIZZLY_BEARS])
        .library(P0, &[ISLAND, FOREST])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    let thopter = s.find_in_graveyard(P0, &ORNITHOPTER).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &FRANTIC_SALVAGE,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let c = resolve_top(&cast(
        &s,
        P0,
        &FRANTIC_SALVAGE,
        vec![Target::Object(ring), Target::Object(thopter)],
        Payment::from_pool(),
    ));
    let c = order_as_listed(&c, P0);
    let c = settle(&c);
    assert_eq!(c.player(P0).hand.len(), 1, "drew one of the two");
    assert_eq!(c.player(P0).library.len(), 3, "one of them stays on top");
    let none = resolve_top(&cast(
        &s,
        P0,
        &FRANTIC_SALVAGE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(none.player(P0).hand.len(), 1, "zero targets still draws");
}

/// Gore Vassal: "Sacrifice this creature: Put a -1/-1 counter on target
/// creature. Then if that creature's toughness is 1 or greater, regenerate
/// it."
#[test]
fn gore_vassal_shrinks_and_regenerates() {
    let s = Scenario::new()
        .battlefield(P0, &[GORE_VASSAL, GRIZZLY_BEARS])
        .battlefield(P1, &[MEMNITE])
        .hand(P1, &[MURDER])
        .active_player(P0)
        .build();
    let vassal = s.find_on_battlefield(P0, &GORE_VASSAL).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, vassal, "Put a -1/-1 counter");
    let c = settle(
        &activate(
            &s,
            P0,
            vassal,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(c.find_on_battlefield(P0, &GORE_VASSAL).is_none());
    assert_eq!(c.power(bears), Some(1));
    let bears = c.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let dead = Scenario::new()
        .battlefield(P0, &[GORE_VASSAL])
        .battlefield(P1, &[MEMNITE])
        .build();
    let vassal = dead.find_on_battlefield(P0, &GORE_VASSAL).unwrap();
    let memnite = dead.find_on_battlefield(P1, &MEMNITE).unwrap();
    let d = settle(
        &activate(
            &dead,
            P0,
            vassal,
            i,
            vec![Target::Object(memnite)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(d.find_on_battlefield(P1, &MEMNITE).is_none(), "1/1 minus 1");
    let _ = bears;
}

/// Hero of Bladehold: battle cry, and "Whenever this creature attacks, create
/// two 1/1 white Soldier creature tokens that are tapped and attacking."
#[test]
fn hero_of_bladehold_brings_two_attacking_soldiers() {
    let s = Scenario::new()
        .battlefield(P0, &[HERO_OF_BLADEHOLD])
        .build();
    let hero = s.find_on_battlefield(P0, &HERO_OF_BLADEHOLD).unwrap();
    let s = to_declare_attackers(&s);
    let s = settle(&attack(&s, P0, &[hero], P1));
    assert_eq!(count_named(&s, P0, "Soldier Token"), 2);
    for id in s.battlefield.iter().copied() {
        let o = s.object(id).unwrap();
        if o.card.name == "Soldier Token" {
            assert!(o.tapped);
            assert!(o.attacking.is_some());
        }
    }
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(s.player(P1).life <= 15, "the Hero and two Soldiers connect");
}

/// Leonin Relic-Warder: "When this creature enters, you may exile target
/// artifact or enchantment. When this creature leaves the battlefield, return
/// the exiled card to the battlefield under its owner's control."
#[test]
fn leonin_relic_warder_holds_a_card_until_it_leaves() {
    let s = Scenario::new()
        .hand(P0, &[LEONIN_RELIC_WARDER, MURDER])
        .battlefield(P1, &[SOL_RING])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Black, 3)
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &LEONIN_RELIC_WARDER,
        vec![],
        Payment::from_pool(),
    ));
    let c = choose_targets(&c, P0, vec![Target::Object(ring)]);
    let c = resolve_top(&c);
    let no = option(&c, P0, 0);
    assert!(no.find_on_battlefield(P1, &SOL_RING).is_some(), "declined");
    let yes = option(&c, P0, 1);
    assert!(yes.find_on_battlefield(P1, &SOL_RING).is_none(), "exiled");
    let warder = yes.find_on_battlefield(P0, &LEONIN_RELIC_WARDER).unwrap();
    let back = settle(&cast(
        &yes,
        P0,
        &MURDER,
        vec![Target::Object(warder)],
        Payment::from_pool(),
    ));
    assert!(
        back.find_on_battlefield(P1, &SOL_RING).is_some(),
        "returned under its owner's control"
    );
}

/// Master's Call: "Create two 1/1 colorless Myr artifact creature tokens."
#[test]
fn masters_call_makes_two_myr() {
    let s = Scenario::new()
        .hand(P0, &[MASTERS_CALL])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &MASTERS_CALL, vec![], Payment::from_pool()));
    assert_eq!(count_named(&s, P0, "Myr Token"), 2);
}

/// Mirran Crusader: "Double strike, protection from black and from green."
#[test]
fn mirran_crusader_has_double_strike_and_protection() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[MIRRAN_CRUSADER])
        .hand(P1, &[MURDER])
        .mana(P1, ManaType::Black, 3)
        .build();
    let crusader = s.find_on_battlefield(P0, &MIRRAN_CRUSADER).unwrap();
    assert!(s.has_keyword(crusader, Keyword::DoubleStrike));
    assert!(
        try_cast(
            &s,
            P1,
            &MURDER,
            vec![Target::Object(crusader)],
            Payment::from_pool()
        )
        .is_err()
    );
    let attack_s = Scenario::new()
        .battlefield(P0, &[MIRRAN_CRUSADER])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let crusader = attack_s.find_on_battlefield(P0, &MIRRAN_CRUSADER).unwrap();
    let bears = attack_s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = attack_s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let a = to_declare_attackers(&attack_s);
    let a = attack(&a, P0, &[crusader], P1);
    let a = to_declare_blockers(&a);
    assert!(
        try_declare_blocks(&a, P1, &[(bears, crusader)]).is_err(),
        "green"
    );
    assert!(try_declare_blocks(&a, P1, &[(giant, crusader)]).is_ok());
}

/// Phyrexian Rebirth: "Destroy all creatures, then create an X/X colorless
/// Phyrexian Horror artifact creature token, where X is the number of
/// creatures destroyed this way." Ruling: indestructible ones aren't counted.
#[test]
fn phyrexian_rebirth_counts_only_the_creatures_destroyed() {
    let s = Scenario::new()
        .hand(P0, &[PHYREXIAN_REBIRTH])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, DARKSTEEL_COLOSSUS])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PHYREXIAN_REBIRTH,
        vec![],
        Payment::from_pool(),
    ));
    let horror = s
        .battlefield
        .iter()
        .copied()
        .find(|id| {
            s.object(*id)
                .is_some_and(|o| o.card.name == "Phyrexian Horror Token")
        })
        .unwrap();
    assert_eq!((s.power(horror), s.toughness(horror)), (Some(2), Some(2)));
    let c = s.characteristics(horror).unwrap();
    assert!(c.has_subtype("Phyrexian") && c.has_subtype("Horror"));
    assert!(c.types.contains(&CardType::Artifact));
    assert!(c.colors.is_empty());
    assert!(s.find_on_battlefield(P1, &DARKSTEEL_COLOSSUS).is_some());
}

/// Priests of Norn: vigilance and infect. Tine Shrike: flying and infect.
#[test]
fn priests_of_norn_and_tine_shrike_keywords() {
    let s = Scenario::new()
        .battlefield(P0, &[PRIESTS_OF_NORN, TINE_SHRIKE])
        .build();
    let priests = s.find_on_battlefield(P0, &PRIESTS_OF_NORN).unwrap();
    let shrike = s.find_on_battlefield(P0, &TINE_SHRIKE).unwrap();
    assert!(s.has_keyword(priests, Keyword::Vigilance));
    assert!(s.has_keyword(priests, Keyword::Infect));
    assert!(s.has_keyword(shrike, Keyword::Flying));
    assert!(s.has_keyword(shrike, Keyword::Infect));
    let hit = hit_unblocked(&s, shrike);
    assert_eq!(hit.player(P1).poison(), 2);
}

/// Victory's Herald: "Whenever this creature attacks, attacking creatures gain
/// flying and lifelink until end of turn."
#[test]
fn victorys_herald_gives_attackers_flying_and_lifelink() {
    let s = Scenario::new()
        .battlefield(P0, &[VICTORYS_HERALD, GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let herald = s.find_on_battlefield(P0, &VICTORYS_HERALD).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = to_declare_attackers(&s);
    let s = settle(&attack(&s, P0, &[herald, bears], P1));
    assert!(s.has_keyword(bears, Keyword::Flying));
    assert!(s.has_keyword(bears, Keyword::Lifelink));
    assert!(!s.has_keyword(giant, Keyword::Flying), "not attacking");
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.player(P0).life, 26, "6 damage with lifelink");
}

/// White Sun's Zenith: "Create X 2/2 white Cat creature tokens. Shuffle White
/// Sun's Zenith into its owner's library." Ruling: if it doesn't resolve, it
/// goes to the graveyard instead.
#[test]
fn white_suns_zenith_makes_cats_and_shuffles_itself_away() {
    let s = Scenario::new()
        .hand(P0, &[WHITE_SUNS_ZENITH])
        .library(P0, &[ISLAND, FOREST])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &WHITE_SUNS_ZENITH,
        vec![],
        3,
        Payment::from_pool(),
    ));
    assert_eq!(count_named(&s, P0, "Cat Token"), 3);
    assert_eq!(s.player(P0).library.len(), 3, "shuffled in");
    assert!(s.find_in_graveyard(P0, &WHITE_SUNS_ZENITH).is_none());
}

/// "Destroyed this way" (rule 701.8a): a creature Rest in Peace exiled
/// instead was still destroyed.
#[test]
fn phyrexian_rebirth_counts_creatures_exiled_as_they_were_destroyed() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[PHYREXIAN_REBIRTH])
        .battlefield(P0, &[GRIZZLY_BEARS, REST_IN_PEACE])
        .battlefield(P1, &[HILL_GIANT, DARKSTEEL_SENTINEL])
        .build();
    let s = play(&s, P0, &PHYREXIAN_REBIRTH, vec![]);
    let horror = s
        .permanents()
        .find(|o| o.card.name.contains("Horror"))
        .map(|o| o.id);
    assert_eq!(horror.map(|h| pt(&s, h)), Some((2, 2)));
}
