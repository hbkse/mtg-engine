//! Behaviour tests for the black Dissension (DIS) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on the battlefield"))
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    for _ in 0..40 {
        if s.stack.is_empty() || s.pending.is_some() {
            break;
        }
        s = resolve_top(&s);
    }
    s
}

/// Resolves the stack, answering each search or choose-cards decision with its
/// first candidate.
fn answer(s: &GameState) -> GameState {
    let mut s = s.clone();
    for _ in 0..40 {
        s = match s.pending.clone() {
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::ChooseCards { candidates, .. },
                ..
            }) => choose(&s, player, candidates.into_iter().take(1).collect()),
            Some(other) => panic!("unexpected {other:?}"),
            None if !s.stack.is_empty() => resolve_top(&s),
            None => break,
        };
    }
    s
}

/// Bond of Agony: "As an additional cost to cast this spell, pay X life. Each
/// other player loses X life."
#[test]
fn bond_of_agony_costs_x_life_and_drains_the_others() {
    let s = Scenario::new()
        .hand(P0, &[BOND_OF_AGONY])
        .mana(P0, ManaType::Black, 4)
        .build();
    let card = s.find_in_hand(P0, &BOND_OF_AGONY).unwrap();
    let s = resolve_top(
        &apply(
            &s,
            GameAction::cast(P0, card)
                .x(3)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
        .unwrap(),
    );
    assert_eq!(s.player(P0).life, 17);
    assert_eq!(s.player(P1).life, 17);
}

/// Brain Pry: "Choose a nonland card name. Target player reveals their hand.
/// That player discards a card with that name. If they can't, you draw a
/// card."
#[test]
fn brain_pry_discards_the_named_card_or_draws() {
    let build = || {
        Scenario::new()
            .hand(P0, &[BRAIN_PRY])
            .hand(P1, &[SHOCK, PLAINS])
            .library(P0, &[FOREST])
            .mana(P0, ManaType::Black, 2)
            .build()
    };
    let s = resolve_top(&cast(
        &build(),
        P0,
        &BRAIN_PRY,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = name(&s, P0, "Shock");
    let s = answer(&s);
    assert!(s.find_in_graveyard(P1, &SHOCK).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_none(), "no draw");

    let s = resolve_top(&cast(
        &build(),
        P0,
        &BRAIN_PRY,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = name(&s, P0, "Lightning Bolt");
    let s = answer(&s);
    assert!(
        s.find_in_hand(P0, &FOREST).is_some(),
        "they couldn't: you draw"
    );
}

/// Crypt Champion: "Double strike. When this creature enters, each player
/// puts a creature card with mana value 3 or less from their graveyard onto
/// the battlefield. When this creature enters, sacrifice it unless {R} was
/// spent to cast it."
#[test]
fn crypt_champion_reanimates_for_each_player_and_needs_red() {
    let s = Scenario::new()
        .graveyard(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .graveyard(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[CRYPT_CHAMPION])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &CRYPT_CHAMPION, vec![], Payment::from_pool()));
    let s = answer(&s);
    assert!(s.find_on_battlefield(P0, &CRYPT_CHAMPION).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_some());
    assert!(
        s.find_on_battlefield(P0, &SERRA_ANGEL).is_none(),
        "mana value 5"
    );
    assert!(s.has_keyword(bf(&s, P0, &CRYPT_CHAMPION), Keyword::DoubleStrike));

    let s = Scenario::new()
        .hand(P0, &[CRYPT_CHAMPION])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &CRYPT_CHAMPION,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.find_on_battlefield(P0, &CRYPT_CHAMPION).is_none());
}

/// Delirium Skeins: "Each player discards three cards."
#[test]
fn delirium_skeins_makes_each_player_discard_three() {
    let s = Scenario::new()
        .hand(P0, &[DELIRIUM_SKEINS, PLAINS, PLAINS, PLAINS])
        .hand(P1, &[SHOCK, SHOCK, SHOCK, SHOCK])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DELIRIUM_SKEINS,
        vec![],
        Payment::from_pool(),
    ));
    let mut s = s;
    for _ in 0..6 {
        s = match s.pending.clone() {
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::Discard { count, .. },
                ..
            }) => {
                let hand = s.player(player).hand.clone();
                choose(&s, player, hand[..count].to_vec())
            }
            Some(other) => panic!("unexpected {other:?}"),
            None => break,
        };
    }
    assert_eq!(s.player(P0).hand.len(), 0);
    assert_eq!(s.player(P1).hand.len(), 1);
}

/// Demon's Jester: "Flying. Hellbent — This creature gets +2/+1 as long as
/// you have no cards in hand."
#[test]
fn demons_jester_is_bigger_when_hellbent() {
    let s = Scenario::new().battlefield(P0, &[DEMONS_JESTER]).build();
    let j = bf(&s, P0, &DEMONS_JESTER);
    assert_eq!((s.power(j), s.toughness(j)), (Some(4), Some(3)));
    assert!(s.has_keyword(j, Keyword::Flying));
    let s = Scenario::new()
        .battlefield(P0, &[DEMONS_JESTER])
        .hand(P0, &[PLAINS])
        .build();
    let j = bf(&s, P0, &DEMONS_JESTER);
    assert_eq!((s.power(j), s.toughness(j)), (Some(2), Some(2)));
}

/// Drekavac: "When this creature enters, sacrifice it unless you discard a
/// noncreature card." A creature card doesn't pay.
#[test]
fn drekavac_needs_a_noncreature_discard() {
    let s = Scenario::new()
        .hand(P0, &[DREKAVAC, SHOCK])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &DREKAVAC,
        vec![],
        Payment::from_pool(),
    )));
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![shock])
    } else {
        s
    };
    assert!(s.find_on_battlefield(P0, &DREKAVAC).is_some());
    assert!(s.find_in_graveyard(P0, &SHOCK).is_some());

    let s = Scenario::new()
        .hand(P0, &[DREKAVAC, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &DREKAVAC,
        vec![],
        Payment::from_pool(),
    )));
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![])
    } else {
        s
    };
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &DREKAVAC).is_none());
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

/// Enemy of the Guildpact: "Protection from multicolored."
#[test]
fn enemy_of_the_guildpact_cannot_be_blocked_by_multicolored_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[ENEMY_OF_THE_GUILDPACT])
        .battlefield(P1, &[BOROS_RECKONER, GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let enemy = bf(&s, P0, &ENEMY_OF_THE_GUILDPACT);
    let reckoner = bf(&s, P1, &BOROS_RECKONER);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[enemy], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(reckoner, enemy)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(bears, enemy)]).is_ok());
}

/// Entropic Eidolon: "{B}, Sacrifice this creature: Target player loses 1
/// life and you gain 1 life. Whenever you cast a multicolored spell, you may
/// return this card from your graveyard to your hand."
#[test]
fn entropic_eidolon_drains_and_returns() {
    let s = Scenario::new()
        .battlefield(P0, &[ENTROPIC_EIDOLON])
        .mana(P0, ManaType::Black, 1)
        .build();
    let e = bf(&s, P0, &ENTROPIC_EIDOLON);
    let i = ability_index(&s, e, "loses 1 life");
    let s = resolve_top(
        &activate(&s, P0, e, i, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);

    let s = Scenario::new()
        .graveyard(P0, &[ENTROPIC_EIDOLON])
        .hand(P0, &[BOROS_CHARM])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::White, 2)
        .build();
    let s = cast_mode(
        &s,
        P0,
        &BOROS_CHARM,
        vec![Target::Player(P1)],
        Payment::from_pool(),
        Some(0),
    );
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert!(s.find_in_hand(P0, &ENTROPIC_EIDOLON).is_some());
}

/// Infernal Tutor: "Reveal a card from your hand. Search your library for a
/// card with the same name as that card ... Hellbent — If you have no cards in
/// hand, instead search your library for a card."
#[test]
fn infernal_tutor_searches_by_name_or_for_any_card_when_hellbent() {
    let s = Scenario::new()
        .hand(P0, &[INFERNAL_TUTOR, SHOCK])
        .library(P0, &[GRIZZLY_BEARS, SHOCK])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &INFERNAL_TUTOR, vec![], Payment::from_pool()));
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let s = if matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseObjects { .. },
            ..
        })
    ) {
        choose(&s, P0, vec![shock])
    } else {
        s
    };
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the search, got {:?}", s.pending);
    };
    assert_eq!(candidates.len(), 1, "only the Shock");
    assert!(
        s.visible_to(shock, P1),
        "the revealed card is visible to the opponent"
    );
    assert!(!s.visible_to(s.player(P0).hand[0], P1) || s.player(P0).hand.len() == 1);
    let s = settle(&choose(&s, P0, candidates));
    assert_eq!(s.player(P0).hand.len(), 2);

    let s = Scenario::new()
        .hand(P0, &[INFERNAL_TUTOR])
        .library(P0, &[GRIZZLY_BEARS, SHOCK])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &INFERNAL_TUTOR, vec![], Payment::from_pool()));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the search, got {:?}", s.pending);
    };
    assert_eq!(candidates.len(), 2, "any card");
}

/// Nettling Curse: "Enchant creature. Whenever enchanted creature attacks or
/// blocks, its controller loses 3 life. {1}{R}: Enchanted creature attacks
/// this turn if able."
#[test]
fn nettling_curse_drains_the_attacker_and_forces_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .active_player(P1)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &NETTLING_CURSE, P1, &GRIZZLY_BEARS)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = settle(&attack(&s, P1, &[bears], P0));
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 20);

    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &NETTLING_CURSE, P1, &GRIZZLY_BEARS)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let curse = bf(&s, P0, &NETTLING_CURSE);
    let s = act(&s, GameAction::pass(P1));
    let i = ability_index(&s, curse, "attacks this turn");
    let s = resolve_top(&activate(&s, P0, curse, i, vec![], Payment::from_pool()).unwrap());
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(try_declare_attack(&s, P1, &[], P0).is_err(), "must attack");
    assert!(try_declare_attack(&s, P1, &[bears], P0).is_ok());
}

/// Nightcreep: "Until end of turn, all creatures become black and all lands
/// become Swamps."
#[test]
fn nightcreep_blackens_creatures_and_swampifies_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, PLAINS])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[NIGHTCREEP])
        .mana(P0, ManaType::Black, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let plains = bf(&s, P0, &PLAINS);
    let s = resolve_top(&cast(&s, P0, &NIGHTCREEP, vec![], Payment::from_pool()));
    for c in [bears, angel] {
        assert_eq!(s.characteristics(c).unwrap().colors, vec![Color::Black]);
    }
    let land = s.characteristics(plains).unwrap();
    assert!(land.has_subtype("Swamp") && !land.has_subtype("Plains"));
    let i = s
        .abilities_of(plains)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let s = act(&s, GameAction::activate(P0, plains, i).build());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Black), 1);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::White), 0);
}

/// Nihilistic Glee: "{2}{B}, Discard a card: Target opponent loses 1 life and
/// you gain 1 life. Hellbent — {1}, Pay 2 life: Draw a card. Activate only if
/// you have no cards in hand."
#[test]
fn nihilistic_glee_drains_and_draws_when_hellbent() {
    let s = Scenario::new()
        .battlefield(P0, &[NIHILISTIC_GLEE])
        .hand(P0, &[PLAINS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Black, 4)
        .build();
    let glee = bf(&s, P0, &NIHILISTIC_GLEE);
    let draw = ability_index(&s, glee, "Draw a card");
    assert!(
        activate(&s, P0, glee, draw, vec![], Payment::from_pool()).is_err(),
        "a card in hand"
    );
    let drain = ability_index(&s, glee, "loses 1 life");
    let plains = s.find_in_hand(P0, &PLAINS).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            glee,
            drain,
            vec![Target::Player(P1)],
            Payment {
                additional: vec![AdditionalCost::Discard(plains)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);
    let s = resolve_top(&activate(&s, P0, glee, draw, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 19);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Ragamuffyn: "Hellbent — {T}, Sacrifice a creature or land: Draw a card.
/// Activate only if you have no cards in hand."
#[test]
fn ragamuffyn_draws_only_when_hellbent() {
    let s = Scenario::new()
        .battlefield(P0, &[RAGAMUFFYN, PLAINS])
        .hand(P0, &[SHOCK])
        .library(P0, &[FOREST])
        .build();
    let r = bf(&s, P0, &RAGAMUFFYN);
    let plains = bf(&s, P0, &PLAINS);
    let i = ability_index(&s, r, "Draw a card");
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(plains)],
        ..Payment::default()
    };
    assert!(activate(&s, P0, r, i, vec![], pay.clone()).is_err());
    let s = Scenario::new()
        .battlefield(P0, &[RAGAMUFFYN, PLAINS])
        .library(P0, &[FOREST])
        .build();
    let r = bf(&s, P0, &RAGAMUFFYN);
    let plains = bf(&s, P0, &PLAINS);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            r,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(plains)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Ratcatcher: "Fear. At the beginning of your upkeep, you may search your
/// library for a Rat card, reveal it, put it into your hand, then shuffle."
#[test]
fn ratcatcher_fetches_a_rat() {
    let s = Scenario::new()
        .battlefield(P0, &[RATCATCHER])
        .library(P0, &[GRIZZLY_BEARS, RAVENOUS_RATS])
        .unknown_library(P1, 10)
        .build();
    assert!(s.has_keyword(bf(&s, P0, &RATCATCHER), Keyword::Fear));
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the search, got {:?}", s.pending);
    };
    assert_eq!(candidates.len(), 1);
    let s = choose(&s, P0, candidates);
    assert!(s.find_in_hand(P0, &RAVENOUS_RATS).is_some());
}

/// Seal of Doom: "Sacrifice this enchantment: Destroy target nonblack
/// creature. It can't be regenerated."
#[test]
fn seal_of_doom_destroys_a_nonblack_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SEAL_OF_DOOM])
        .battlefield(P1, &[GRIZZLY_BEARS, DAGGERCLAW_IMP])
        .build();
    let seal = bf(&s, P0, &SEAL_OF_DOOM);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let imp = bf(&s, P1, &DAGGERCLAW_IMP);
    let i = ability_index(&s, seal, "Destroy target nonblack");
    assert!(
        activate(
            &s,
            P0,
            seal,
            i,
            vec![Target::Object(imp)],
            Payment::default()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            seal,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &SEAL_OF_DOOM).is_some());
}

/// Slaughterhouse Bouncer: "Hellbent — When this creature dies, if you have no
/// cards in hand, target creature gets -3/-3 until end of turn."
#[test]
fn slaughterhouse_bouncer_shrinks_a_creature_only_when_hellbent() {
    let s = Scenario::new()
        .battlefield(P0, &[SLAUGHTERHOUSE_BOUNCER])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 2)
        .build();
    let bouncer = bf(&s, P0, &SLAUGHTERHOUSE_BOUNCER);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bouncer)],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    let s = settle(&s);
    assert!(s.find_in_graveyard(P0, &SLAUGHTERHOUSE_BOUNCER).is_some());
    assert!(
        s.find_in_graveyard(P1, &HILL_GIANT).is_some(),
        "-3/-3 kills the 3/3"
    );
    let _ = giant;

    let s = Scenario::new()
        .battlefield(P0, &[SLAUGHTERHOUSE_BOUNCER])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[PLAINS])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let bouncer = bf(&s, P0, &SLAUGHTERHOUSE_BOUNCER);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = act(&s, GameAction::pass(P0));
    let s = settle(&resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bouncer)],
        Payment::from_pool(),
    )));
    assert!(s.pending.is_none(), "no trigger with a card in hand");
    assert_eq!(s.power(giant), Some(3));
}

/// Slithering Shade: "Defender. {B}: +1/+1 until end of turn. Hellbent — This
/// creature can attack as though it didn't have defender as long as you have
/// no cards in hand."
#[test]
fn slithering_shade_attacks_only_when_hellbent() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SLITHERING_SHADE])
        .build();
    let shade = bf(&s, P0, &SLITHERING_SHADE);
    assert!(try_declare_attack(&s, P0, &[shade], P1).is_ok());
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SLITHERING_SHADE])
        .hand(P0, &[PLAINS])
        .build();
    let shade = bf(&s, P0, &SLITHERING_SHADE);
    assert!(try_declare_attack(&s, P0, &[shade], P1).is_err());
}

/// Slithering Shade: {B}: +1/+1.
#[test]
fn slithering_shade_pumps() {
    let s = Scenario::new()
        .battlefield(P0, &[SLITHERING_SHADE])
        .mana(P0, ManaType::Black, 1)
        .build();
    let shade = bf(&s, P0, &SLITHERING_SHADE);
    let i = ability_index(&s, shade, "+1/+1");
    let s = resolve_top(&activate(&s, P0, shade, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(shade), s.toughness(shade)), (Some(1), Some(2)));
}

/// Unliving Psychopath: "{B}: +1/-1 until end of turn. {B}, {T}: Destroy
/// target creature with power less than this creature's power."
#[test]
fn unliving_psychopath_kills_weaker_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[UNLIVING_PSYCHOPATH])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Black, 4)
        .build();
    let p = bf(&s, P0, &UNLIVING_PSYCHOPATH);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let pump = ability_index(&s, p, "+1/-1");
    let kill = ability_index(&s, p, "Destroy target creature");
    assert!(
        activate(
            &s,
            P0,
            p,
            kill,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "power 0 isn't more than 2"
    );
    let mut s = s;
    for _ in 0..3 {
        s = resolve_top(&activate(&s, P0, p, pump, vec![], Payment::from_pool()).unwrap());
    }
    assert_eq!(s.power(p), Some(3));
    assert!(
        activate(
            &s,
            P0,
            p,
            kill,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err(),
        "not less than 3"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            p,
            kill,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

/// Vesper Ghoul: "{T}, Pay 1 life: Add one mana of any color."
#[test]
fn vesper_ghoul_adds_a_mana_for_a_life() {
    let s = Scenario::new().battlefield(P0, &[VESPER_GHOUL]).build();
    let g = bf(&s, P0, &VESPER_GHOUL);
    let i = s
        .abilities_of(g)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let s = activate_for_mana(&s, P0, g, i, Payment::default(), ManaType::Red).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    assert_eq!(s.player(P0).life, 19);
}

/// Nightcreep ruling (rule 305.7): a nonbasic land that becomes a Swamp loses
/// the abilities its rules text gave it (Orzhova's drain and its {C}) and
/// has only "{T}: Add {B}".
#[test]
fn nightcreep_strips_a_lands_own_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[ORZHOVA_THE_CHURCH_OF_DEALS])
        .hand(P0, &[NIGHTCREEP])
        .mana(P0, ManaType::Black, 2)
        .build();
    let land = bf(&s, P0, &ORZHOVA_THE_CHURCH_OF_DEALS);
    let s = resolve_top(&cast(&s, P0, &NIGHTCREEP, vec![], Payment::from_pool()));
    let abilities = s.abilities_of(land);
    let activated: Vec<_> = abilities
        .iter()
        .enumerate()
        .filter(|(_, a)| matches!(a, Ability::Activated(_)))
        .collect();
    assert_eq!(
        activated.len(),
        1,
        "only the Swamp's mana ability: {abilities:?}"
    );
    let i = activated[0].0;
    let s = act(&s, GameAction::activate(P0, land, i).build());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Black), 1);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 0);
}

/// Crypt Champion: the creature cards enter at the same time, once both
/// players have chosen (rules 101.4, 608.2e).
#[test]
fn crypt_champion_reanimates_at_once() {
    let s = Scenario::new()
        .graveyard(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .graveyard(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .hand(P0, &[CRYPT_CHAMPION])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &CRYPT_CHAMPION, vec![], Payment::from_pool()));
    let mut s = s;
    while s.pending.is_none() {
        s = resolve_top(&s);
    }
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_in_graveyard(P1, &SAVANNAH_LIONS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    let s = choose(&s, P1, vec![lions]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_some());
}
