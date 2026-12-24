//! Behaviour tests for the white New Phyrexia (NPH) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Chancellor of the Annex: "You may reveal this card from your opening
/// hand. If you do, when each opponent casts their first spell of the
/// game, counter that spell unless that player pays {1}." Rulings: the
/// opening hand is the hand after mulligans; revealing doesn't put it
/// anywhere. The opponent's first spell is countered unless they pay {1};
/// their second isn't asked.
#[test]
fn chancellor_of_the_annex_taxes_the_opponents_first_spell() {
    let mut deck0: Vec<OracleId> = vec![CHANCELLOR_OF_THE_ANNEX];
    deck0.extend(vec![PLAINS; 20]);
    let mut deck1: Vec<OracleId> = vec![GRIZZLY_BEARS, GRIZZLY_BEARS];
    deck1.extend(vec![FOREST; 20]);
    let g = Game::new(&deck0, &deck1);
    let chancellor = g.hand(P0, &CHANCELLOR_OF_THE_ANNEX);
    let s = choose(&g.s, P0, vec![chancellor]);
    assert!(s.find_in_hand(P0, &CHANCELLOR_OF_THE_ANNEX).is_some());
    // P1's first turn: two Bears with exactly {1}{G} each in the pool.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    let mut s = s;
    s.player_mut(P1).mana_pool.add(ManaType::Green, 2);
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2, "the Bears and the delayed trigger");
    // The trigger resolves: P1 declines to pay {1}, so the Bears are
    // countered.
    let s = pay(&resolve_top(&s), P1, None);
    assert!(s.stack.is_empty(), "countered");
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    // The second spell isn't taxed.
    let mut s = s;
    s.player_mut(P1).mana_pool.add(ManaType::Green, 2);
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
}

/// Chancellor of the Annex: "Whenever an opponent casts a spell, counter
/// it unless that player pays {1}."
#[test]
fn chancellor_of_the_annex_taxes_every_spell_on_the_battlefield() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANCELLOR_OF_THE_ANNEX])
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P1, ManaType::Green, 3)
        .active_player(P1)
        .build();
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let declined = pay(&s, P1, None);
    assert!(declined.stack.is_empty(), "countered");
    let paid = pay(&s, P1, Some(Payment::from_pool()));
    let paid = resolve_top(&paid);
    assert!(paid.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Due Respect: "Permanents enter tapped this turn. Draw a card." Ruling:
/// permanents already on the battlefield aren't tapped; one entering later
/// this turn is, whoever controls it.
#[test]
fn due_respect_permanents_enter_tapped_this_turn() {
    let s = Scenario::new()
        .hand(P0, &[DUE_RESPECT, FOREST])
        .library(P0, &[PLAINS])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &DUE_RESPECT, vec![], Payment::from_pool()));
    assert!(s.find_in_hand(P0, &PLAINS).is_some(), "drew a card");
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(!s.object(bears).unwrap().tapped);
    let s = play_land(&s, P0, &FOREST);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(s.object(forest).unwrap().tapped);
}

/// Phyrexian Unlife: "You don't lose the game for having 0 or less life.
/// As long as you have 0 or less life, all damage is dealt to you as
/// though its source had infect." Rulings: damage that brings you to 0
/// or less is life loss; damage after that gives poison counters.
#[test]
fn phyrexian_unlife_turns_damage_into_poison_below_one_life() {
    let s = Scenario::new()
        .battlefield(P0, &[PHYREXIAN_UNLIFE])
        .life(P0, 2)
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bolt = |s: &GameState| {
        let card = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
        let s = cast_from(s, P0, card, vec![Target::Player(P0)], Payment::from_pool()).unwrap();
        resolve_top(&s)
    };
    let s = bolt(&s);
    assert_eq!((s.player(P0).life, s.player(P0).poison()), (-1, 0));
    assert_eq!(
        s.player(P0).status,
        PlayerStatus::InGame,
        "still in the game"
    );
    let s = bolt(&s);
    assert_eq!((s.player(P0).life, s.player(P0).poison()), (-1, 3));
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn life_payment(n: u32) -> Payment {
    Payment {
        phyrexian_life: n,
        ..Payment::from_pool()
    }
}

fn all_on_battlefield(s: &GameState, player: PlayerId, card: &OracleId) -> Vec<ObjectId> {
    s.battlefield
        .iter()
        .copied()
        .filter(|id| {
            s.object(*id)
                .is_some_and(|o| o.controller == player && o.card.oracle_id.as_ref() == Some(card))
        })
        .collect()
}

fn token_golems(s: &GameState) -> Vec<ObjectId> {
    s.battlefield
        .iter()
        .copied()
        .filter(|id| {
            let o = s.object(*id).unwrap();
            o.card.is_token && s.characteristics(*id).unwrap().has_subtype("Golem")
        })
        .collect()
}

/// Apostle's Blessing: "({W/P} can be paid with either {W} or 2 life.) Target
/// artifact or creature you control gains protection from artifacts or from
/// the color of your choice until end of turn." The color is chosen on
/// resolution.
#[test]
fn apostles_blessing_protects_from_a_chosen_color() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[APOSTLES_BLESSING])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::Colorless, 1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let c = cast(
        &s,
        P0,
        &APOSTLES_BLESSING,
        vec![Target::Object(bears)],
        life_payment(1),
    );
    assert_eq!(c.player(P0).life, 18, "2 life for {{W/P}}");
    let c = resolve_top(&c);
    // Choose the color protection (the second option), then red.
    let c = option(&c, P0, 1);
    let red = Color::ALL.iter().position(|x| *x == Color::Red).unwrap();
    let c = option(&c, P0, red);
    assert!(c.pending.is_none());
    // Protection from red: P1's Shock can't target it.
    let c = act(&c, GameAction::pass(P0));
    assert!(
        try_cast(
            &c,
            P1,
            &SHOCK,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Apostle's Blessing, the other choice: protection from artifacts makes an
/// Equipment fall off (ruling).
#[test]
fn apostles_blessing_protection_from_artifacts_unattaches_equipment() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &VIRIDIAN_CLAW, P0, &GRIZZLY_BEARS)
        .hand(P0, &[APOSTLES_BLESSING])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let claw = s.find_on_battlefield(P0, &VIRIDIAN_CLAW).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &APOSTLES_BLESSING,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let c = option(&c, P0, 0);
    let c = act(&c, GameAction::pass(P0));
    assert_eq!(c.player(P0).life, 20, "paid with {{W}}");
    assert_eq!(c.object(claw).unwrap().attached_to, None);
}

/// Apostle's Blessing targets only an artifact or creature you control.
#[test]
fn apostles_blessing_needs_your_own_artifact_or_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .battlefield(P0, &[SOL_RING, ISLAND])
        .hand(P0, &[APOSTLES_BLESSING])
        .mana(P0, ManaType::White, 2)
        .build();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    for bad in [theirs, island] {
        assert!(
            try_cast(
                &s,
                P0,
                &APOSTLES_BLESSING,
                vec![Target::Object(bad)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
    assert!(
        try_cast(
            &s,
            P0,
            &APOSTLES_BLESSING,
            vec![Target::Object(ring)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

/// Auriok Survivors: "When this creature enters, you may return target
/// Equipment card from your graveyard to the battlefield. If you do, you may
/// attach it to this creature."
#[test]
fn auriok_survivors_returns_and_attaches_equipment() {
    let build = || {
        Scenario::new()
            .hand(P0, &[AURIOK_SURVIVORS])
            .graveyard(P0, &[VIRIDIAN_CLAW, GRIZZLY_BEARS])
            .graveyard(P1, &[SILVERSKIN_ARMOR])
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Colorless, 5)
            .build()
    };
    let s = build();
    let claw = s.find_in_graveyard(P0, &VIRIDIAN_CLAW).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_in_graveyard(P1, &SILVERSKIN_ARMOR).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &AURIOK_SURVIVORS,
        vec![],
        Payment::from_pool(),
    ));
    // Only your own Equipment card is a legal target.
    for bad in [bears, theirs] {
        assert!(
            apply(
                &c,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(bad)]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let c = choose_targets(&c, P0, vec![Target::Object(claw)]);
    let c = resolve_top(&c);
    let both = option(&option(&c, P0, 1), P0, 1);
    let survivors = both.find_on_battlefield(P0, &AURIOK_SURVIVORS).unwrap();
    let claw_now = both.find_on_battlefield(P0, &VIRIDIAN_CLAW).unwrap();
    assert_eq!(both.object(claw_now).unwrap().attached_to, Some(survivors));
    assert_eq!(both.power(survivors), Some(5));
    // Return it but don't attach.
    let no_attach = option(&option(&c, P0, 1), P0, 0);
    let claw_now = no_attach.find_on_battlefield(P0, &VIRIDIAN_CLAW).unwrap();
    assert_eq!(no_attach.object(claw_now).unwrap().attached_to, None);
    // Don't return it.
    let none = option(&c, P0, 0);
    assert!(none.find_in_graveyard(P0, &VIRIDIAN_CLAW).is_some());
    assert!(none.pending.is_none());
}

/// Blade Splicer: "create a 3/3 colorless Phyrexian Golem artifact creature
/// token. Golems you control have first strike." The grant lasts while the
/// Splicer is on the battlefield and covers only your Golems.
#[test]
fn blade_splicer_gives_golems_first_strike() {
    let s = Scenario::new()
        .hand(P0, &[BLADE_SPLICER, LIGHTNING_BOLT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let c = settle(&resolve_top(&cast(
        &s,
        P0,
        &BLADE_SPLICER,
        vec![],
        Payment::from_pool(),
    )));
    let golems = token_golems(&c);
    assert_eq!(golems.len(), 1);
    let golem = golems[0];
    assert_eq!((c.power(golem), c.toughness(golem)), (Some(3), Some(3)));
    assert!(c.characteristics(golem).unwrap().has_subtype("Phyrexian"));
    assert!(c.has_keyword(golem, Keyword::FirstStrike));
    let bears = c.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(!c.has_keyword(bears, Keyword::FirstStrike));
    let splicer = c.find_on_battlefield(P0, &BLADE_SPLICER).unwrap();
    assert!(
        !c.has_keyword(splicer, Keyword::FirstStrike),
        "the Splicer isn't a Golem"
    );
    // Without the Splicer the Golem loses first strike.
    let c = settle(&resolve_top(&cast(
        &c,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(splicer)],
        Payment::from_pool(),
    )));
    assert!(c.find_on_battlefield(P0, &BLADE_SPLICER).is_none());
    assert!(!c.has_keyword(golem, Keyword::FirstStrike));
}

/// Blade Splicer doesn't give an opponent's Golem first strike.
#[test]
fn blade_splicer_ignores_opponents_golems() {
    let s = Scenario::new()
        .battlefield(P0, &[BLADE_SPLICER, PRECURSOR_GOLEM])
        .battlefield(P1, &[PRECURSOR_GOLEM])
        .build();
    let mine = s.find_on_battlefield(P0, &PRECURSOR_GOLEM).unwrap();
    let theirs = s.find_on_battlefield(P1, &PRECURSOR_GOLEM).unwrap();
    assert!(
        s.has_keyword(mine, Keyword::FirstStrike),
        "a Golem you control"
    );
    assert!(!s.has_keyword(theirs, Keyword::FirstStrike));
}

/// Sensor Splicer: "Golem creatures you control have vigilance."
#[test]
fn sensor_splicer_gives_golems_vigilance() {
    let s = Scenario::new()
        .hand(P0, &[SENSOR_SPLICER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let c = settle(&resolve_top(&cast(
        &s,
        P0,
        &SENSOR_SPLICER,
        vec![],
        Payment::from_pool(),
    )));
    let golem = token_golems(&c)[0];
    assert!(c.has_keyword(golem, Keyword::Vigilance));
    let bears = c.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(!c.has_keyword(bears, Keyword::Vigilance));
}

/// Cathedral Membrane: "Defender. When this creature dies during combat, it
/// deals 6 damage to each creature it blocked this combat." It's an artifact
/// creature.
#[test]
fn cathedral_membrane_hits_what_it_blocked_when_it_dies() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[CATHEDRAL_MEMBRANE])
        .battlefield(P1, &[HEXPLATE_GOLEM])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let membrane = s.find_on_battlefield(P0, &CATHEDRAL_MEMBRANE).unwrap();
    let golem = s.find_on_battlefield(P1, &HEXPLATE_GOLEM).unwrap();
    assert!(s.has_keyword(membrane, Keyword::Defender));
    let a = attack(&to_declare_attackers(&s), P1, &[golem], P0);
    let b = block(&to_declare_blockers(&a), P0, membrane, golem);
    let c = advance_until(&b, |s| {
        s.turn.step == Step::CombatDamage && !s.stack.is_empty()
    });
    assert!(c.find_on_battlefield(P0, &CATHEDRAL_MEMBRANE).is_none());
    let c = resolve_top(&c);
    assert_eq!(c.object(golem).unwrap().damage, 6);
}

/// Cathedral Membrane ruling: it triggers however it died during combat (not
/// only from combat damage), and the 6 damage goes to the creature it blocked.
#[test]
fn cathedral_membrane_triggers_on_any_death_during_combat() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[CATHEDRAL_MEMBRANE, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[HEXPLATE_GOLEM])
        .hand(P0, &[SHATTER])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let membrane = s.find_on_battlefield(P0, &CATHEDRAL_MEMBRANE).unwrap();
    let golem = s.find_on_battlefield(P1, &HEXPLATE_GOLEM).unwrap();
    let mountains = all_on_battlefield(&s, P0, &MOUNTAIN);
    let a = attack(&to_declare_attackers(&s), P1, &[golem], P0);
    let b = block(&to_declare_blockers(&a), P0, membrane, golem);
    let b = if b.priority == Some(P0) {
        b
    } else {
        act(&b, GameAction::pass(P1))
    };
    let c = cast(
        &b,
        P0,
        &SHATTER,
        vec![Target::Object(membrane)],
        Payment::tap(&mountains),
    );
    let c = settle(&c);
    assert!(c.find_on_battlefield(P0, &CATHEDRAL_MEMBRANE).is_none());
    assert_eq!(c.object(golem).unwrap().damage, 6);
}

/// Cathedral Membrane dying outside combat deals no damage.
#[test]
fn cathedral_membrane_does_nothing_outside_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[CATHEDRAL_MEMBRANE])
        .battlefield(P1, &[HEXPLATE_GOLEM])
        .hand(P0, &[SHATTER])
        .mana(P0, ManaType::Red, 2)
        .build();
    let membrane = s.find_on_battlefield(P0, &CATHEDRAL_MEMBRANE).unwrap();
    let golem = s.find_on_battlefield(P1, &HEXPLATE_GOLEM).unwrap();
    let c = settle(&resolve_top(&cast(
        &s,
        P0,
        &SHATTER,
        vec![Target::Object(membrane)],
        Payment::from_pool(),
    )));
    assert!(c.find_on_battlefield(P0, &CATHEDRAL_MEMBRANE).is_none());
    assert_eq!(c.object(golem).unwrap().damage, 0);
}

/// Dispatch: "Tap target creature. Metalcraft — If you control three or more
/// artifacts, exile that creature." (It's tapped, then exiled.)
#[test]
fn dispatch_taps_and_with_metalcraft_exiles() {
    let build = |artifacts: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, artifacts)
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[DISPATCH])
            .mana(P0, ManaType::White, 1)
            .build()
    };
    let s = build(&[SOL_RING, VIRIDIAN_CLAW]);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &DISPATCH,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(c.object(bears).unwrap().tapped);
    let s = build(&[SOL_RING, VIRIDIAN_CLAW, FLAYER_HUSK]);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &DISPATCH,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(c.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(c.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
}

/// Elesh Norn, Grand Cenobite: "Vigilance. Other creatures you control get
/// +2/+2. Creatures your opponents control get -2/-2."
#[test]
fn elesh_norn_pumps_yours_and_shrinks_theirs() {
    let s = Scenario::new()
        .battlefield(P0, &[ELESH_NORN_GRAND_CENOBITE, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let norn = s
        .find_on_battlefield(P0, &ELESH_NORN_GRAND_CENOBITE)
        .unwrap();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(s.has_keyword(norn, Keyword::Vigilance));
    assert_eq!((s.power(norn), s.toughness(norn)), (Some(4), Some(7)));
    assert_eq!((s.power(mine), s.toughness(mine)), (Some(4), Some(4)));
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(1), Some(1)));
    // The opponent's 2/2 dies.
    let c = act(&s, GameAction::pass(P0));
    assert!(c.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Exclusion Ritual: "Imprint — When this enchantment enters, exile target
/// nonland permanent. Players can't cast spells with the same name as the
/// exiled card."
#[test]
fn exclusion_ritual_exiles_and_bans_the_name() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST])
        .hand(P0, &[EXCLUSION_RITUAL, GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 4)
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &EXCLUSION_RITUAL,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &c,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(forest)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a land isn't a legal target"
    );
    let c = settle(&choose_targets(&c, P0, vec![Target::Object(bears)]));
    assert!(c.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    // Neither player can cast a Grizzly Bears; other spells are fine.
    assert!(try_cast(&c, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err());
    assert!(try_cast(&c, P0, &HILL_GIANT, vec![], Payment::from_pool()).is_ok());
}

/// Forced Worship: "Enchanted creature can't attack. {2}{W}: Return this Aura
/// to its owner's hand."
#[test]
fn forced_worship_stops_attacks_and_returns_to_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &FORCED_WORSHIP, P0, &GRIZZLY_BEARS)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let worship = s.find_on_battlefield(P0, &FORCED_WORSHIP).unwrap();
    let d = to_declare_attackers(&s);
    assert!(try_declare_attack(&d, P0, &[bears], P1).is_err());
    let i = ability_index(&s, worship, "Return this Aura");
    let c = settle(&activate(&s, P0, worship, i, vec![], Payment::from_pool()).unwrap());
    assert!(c.find_in_hand(P0, &FORCED_WORSHIP).is_some());
    let d = to_declare_attackers(&c);
    assert!(try_declare_attack(&d, P0, &[bears], P1).is_ok());
}

/// Inquisitor Exarch: "choose one — You gain 2 life; or target opponent loses
/// 2 life."
#[test]
fn inquisitor_exarch_gains_or_drains() {
    let build = || {
        Scenario::new()
            .hand(P0, &[INQUISITOR_EXARCH])
            .mana(P0, ManaType::White, 2)
            .build()
    };
    let s = resolve_top(&cast(
        &build(),
        P0,
        &INQUISITOR_EXARCH,
        vec![],
        Payment::from_pool(),
    ));
    let gain = settle(&option(&s, P0, 0));
    assert_eq!(gain.player(P0).life, 22);
    assert_eq!(gain.player(P1).life, 20);
    let s = resolve_top(&cast(
        &build(),
        P0,
        &INQUISITOR_EXARCH,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 1);
    let drain = settle(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(drain.player(P1).life, 18);
    assert_eq!(drain.player(P0).life, 20);
}

/// Lost Leonin and Shriek Raptor have infect (Shriek Raptor flies too).
#[test]
fn lost_leonin_and_shriek_raptor_poison() {
    let s = Scenario::new().battlefield(P0, &[LOST_LEONIN]).build();
    let leonin = s.find_on_battlefield(P0, &LOST_LEONIN).unwrap();
    assert!(s.has_keyword(leonin, Keyword::Infect));
    assert_eq!(hit_unblocked(&s, leonin).player(P1).poison(), 2);
    let s = Scenario::new().battlefield(P0, &[SHRIEK_RAPTOR]).build();
    let raptor = s.find_on_battlefield(P0, &SHRIEK_RAPTOR).unwrap();
    assert!(s.has_keyword(raptor, Keyword::Flying));
    assert!(s.has_keyword(raptor, Keyword::Infect));
    assert_eq!((s.power(raptor), s.toughness(raptor)), (Some(2), Some(3)));
    assert_eq!(hit_unblocked(&s, raptor).player(P1).poison(), 2);
}

/// Loxodon Convert is a vanilla 4/2.
#[test]
fn loxodon_convert_is_a_four_two() {
    let s = Scenario::new().battlefield(P0, &[LOXODON_CONVERT]).build();
    let id = s.find_on_battlefield(P0, &LOXODON_CONVERT).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(4), Some(2)));
}

/// Marrow Shards: "({W/P} can be paid with either {W} or 2 life.) Marrow Shards
/// deals 1 damage to each attacking creature."
#[test]
fn marrow_shards_hits_only_attackers() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[MARROW_SHARDS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let attacker = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let idle = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let defender = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let a = attack(&to_declare_attackers(&s), P1, &[attacker], P0);
    let a = if a.priority == Some(P0) {
        a
    } else {
        act(&a, GameAction::pass(P1))
    };
    let c = resolve_top(&cast(&a, P0, &MARROW_SHARDS, vec![], life_payment(1)));
    assert_eq!(c.player(P0).life, 18);
    assert_eq!(c.object(attacker).unwrap().damage, 1);
    assert_eq!(c.object(idle).unwrap().damage, 0);
    assert_eq!(c.object(defender).unwrap().damage, 0);
}

/// Puresteel Paladin: "Whenever an Equipment you control enters, you may draw
/// a card."
#[test]
fn puresteel_paladin_draws_for_equipment() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[PURESTEEL_PALADIN])
            .hand(P0, &[VIRIDIAN_CLAW])
            .library(P0, &[ISLAND, FOREST])
            .mana(P0, ManaType::Colorless, 2)
            .build()
    };
    let c = resolve_top(&cast(
        &build(),
        P0,
        &VIRIDIAN_CLAW,
        vec![],
        Payment::from_pool(),
    ));
    let c = resolve_top(&c);
    let yes = option(&c, P0, 1);
    assert_eq!(yes.player(P0).hand.len(), 1);
    let no = option(&c, P0, 0);
    assert_eq!(no.player(P0).hand.len(), 0);
}

/// Puresteel Paladin: "Metalcraft — Equipment you control have equip {0} as
/// long as you control three or more artifacts." Ruling: the printed equip
/// stays; without metalcraft nothing is free.
#[test]
fn puresteel_paladin_gives_free_equip_with_metalcraft() {
    let equip_indexes = |s: &GameState, id: ObjectId| -> Vec<usize> {
        s.abilities_of(id)
            .iter()
            .enumerate()
            .filter(|(_, a)| matches!(a, Ability::Equip(_) | Ability::EquipWith(_)))
            .map(|(i, _)| i)
            .collect()
    };
    let free_equip = |s: &GameState| -> bool {
        let claw = s.find_on_battlefield(P0, &VIRIDIAN_CLAW).unwrap();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        equip_indexes(s, claw).into_iter().any(|i| {
            activate(
                s,
                P0,
                claw,
                i,
                vec![Target::Object(bears)],
                Payment::from_pool(),
            )
            .is_ok()
        })
    };
    let with = Scenario::new()
        .battlefield(
            P0,
            &[
                PURESTEEL_PALADIN,
                VIRIDIAN_CLAW,
                SOL_RING,
                FLAYER_HUSK,
                GRIZZLY_BEARS,
            ],
        )
        .build();
    let claw = with.find_on_battlefield(P0, &VIRIDIAN_CLAW).unwrap();
    assert_eq!(equip_indexes(&with, claw).len(), 2, "printed and granted");
    assert!(free_equip(&with));
    let without = Scenario::new()
        .battlefield(
            P0,
            &[PURESTEEL_PALADIN, VIRIDIAN_CLAW, SOL_RING, GRIZZLY_BEARS],
        )
        .build();
    assert!(!free_equip(&without));
}

/// Remember the Fallen: "Choose one or both — return target creature card
/// from your graveyard to your hand; return target artifact card from your
/// graveyard to your hand." Only cards in your graveyard.
#[test]
fn remember_the_fallen_returns_a_creature_an_artifact_or_both() {
    let s = Scenario::new()
        .hand(P0, &[REMEMBER_THE_FALLEN])
        .graveyard(P0, &[GRIZZLY_BEARS, SOL_RING])
        .graveyard(P1, &[VIRIDIAN_CLAW])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    let theirs = s.find_in_graveyard(P1, &VIRIDIAN_CLAW).unwrap();
    let cast_modes = |modes: Vec<usize>, targets: Vec<Target>| {
        let card = s.find_in_hand(P0, &REMEMBER_THE_FALLEN).unwrap();
        apply(
            &s,
            GameAction::cast(P0, card)
                .modes(modes)
                .targets(targets)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    let both = settle(
        &cast_modes(
            vec![0, 1],
            vec![Target::Object(bears), Target::Object(ring)],
        )
        .unwrap(),
    );
    assert!(both.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(both.find_in_hand(P0, &SOL_RING).is_some());
    let one = settle(&cast_modes(vec![1], vec![Target::Object(ring)]).unwrap());
    assert!(one.find_in_hand(P0, &SOL_RING).is_some());
    assert!(one.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(cast_modes(vec![1], vec![Target::Object(theirs)]).is_err());
    assert!(cast_modes(vec![0], vec![Target::Object(ring)]).is_err());
    assert!(cast_modes(vec![], vec![]).is_err(), "at least one mode");
}

/// Shattered Angel: "Flying. Whenever a land an opponent controls enters, you
/// may gain 3 life." Not your own lands.
#[test]
fn shattered_angel_gains_life_for_opponents_lands() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SHATTERED_ANGEL])
        .hand(P1, &[FOREST])
        .build();
    let angel = s.find_on_battlefield(P0, &SHATTERED_ANGEL).unwrap();
    assert!(s.has_keyword(angel, Keyword::Flying));
    let c = play_land(&s, P1, &FOREST);
    let c = resolve_top(&c);
    let yes = option(&c, P0, 1);
    assert_eq!(yes.player(P0).life, 23);
    let no = option(&c, P0, 0);
    assert_eq!(no.player(P0).life, 20);
    // Your own land doesn't trigger it.
    let s = Scenario::new()
        .battlefield(P0, &[SHATTERED_ANGEL])
        .hand(P0, &[FOREST])
        .build();
    let c = play_land(&s, P0, &FOREST);
    assert!(c.stack.is_empty());
}

/// Suture Priest: "Whenever another creature you control enters, you may gain
/// 1 life. Whenever a creature an opponent controls enters, you may have that
/// player lose 1 life."
#[test]
fn suture_priest_gains_for_yours_and_drains_for_theirs() {
    let s = Scenario::new()
        .battlefield(P0, &[SUTURE_PRIEST])
        .hand(P0, &[GRIZZLY_BEARS, SUTURE_PRIEST])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let c = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let c = resolve_top(&c);
    let yes = option(&c, P0, 1);
    assert_eq!(yes.player(P0).life, 21);
    assert_eq!(yes.player(P1).life, 20);
    // A second Priest entering triggers the first (another creature), but
    // not itself: only one prompt.
    let c = resolve_top(&cast(&s, P0, &SUTURE_PRIEST, vec![], Payment::from_pool()));
    let c = resolve_top(&c);
    let c = option(&c, P0, 1);
    assert!(c.pending.is_none() && c.stack.is_empty());
    assert_eq!(c.player(P0).life, 21);
    // An opponent's creature entering.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SUTURE_PRIEST])
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P1, ManaType::Green, 2)
        .build();
    let c = resolve_top(&cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let c = resolve_top(&c);
    let yes = option(&c, P0, 1);
    assert_eq!(yes.player(P1).life, 19);
    assert_eq!(yes.player(P0).life, 20);
    let no = option(&c, P0, 0);
    assert_eq!(no.player(P1).life, 20);
}

/// War Report: "You gain life equal to the number of creatures on the
/// battlefield plus the number of artifacts on the battlefield." Ruling: an
/// artifact creature counts twice.
#[test]
fn war_report_counts_artifact_creatures_twice() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SOL_RING])
        .battlefield(P1, &[MYR_SIRE, HILL_GIANT])
        .hand(P0, &[WAR_REPORT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    // Creatures: Bears, Myr Sire, Hill Giant (3); artifacts: Sol Ring, Myr
    // Sire (2).
    let c = resolve_top(&cast(&s, P0, &WAR_REPORT, vec![], Payment::from_pool()));
    assert_eq!(c.player(P0).life, 25);
}
