//! Behaviour tests for the multicolored March of the Machine (MOM) cards,
//! each checked against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

const DRAGON: OracleId = OracleId::from_static("test-mom-dragon");

/// A 2/2 Dragon with haste.
fn dragon() -> CardDefinition {
    CardDefinition::creature(DRAGON, "Test Dragon", "{1}{R}", &["Dragon"], 2, 2)
        .with_keywords(&[Keyword::Haste])
}

fn attack_at(s: &GameState, attackers: &[(ObjectId, AttackTarget)]) -> GameState {
    act(
        s,
        GameAction::declare_attackers(
            P0,
            attackers
                .iter()
                .map(|(a, t)| AttackDeclaration {
                    attacker: *a,
                    target: *t,
                })
                .collect(),
        )
        .build(),
    )
}

/// Invasion of Kylem: "When this Siege enters, up to two target creatures
/// each get +2/+0 and gain vigilance and haste until end of turn."
#[test]
fn invasion_of_kylem_pumps_up_to_two_creatures() {
    let s = Scenario::new()
        .hand(P0, &[INVASION_OF_KYLEM_VALORS_REACH_TAG_TEAM])
        .permanent(P0, dragon())
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::White, 2)
        .build();
    let d = s.find_on_battlefield(P0, &DRAGON).unwrap();
    let s = try_cast(
        &s,
        P0,
        &INVASION_OF_KYLEM_VALORS_REACH_TAG_TEAM,
        vec![],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(d)]);
    let s = resolve_top(&s);
    assert_eq!(s.power(d), Some(4));
    assert_eq!(s.toughness(d), Some(2));
    assert!(s.has_keyword(d, Keyword::Vigilance));
}

/// Valor's Reach Tag Team (Invasion of Kylem's sorcery back face): cast as
/// the Siege is defeated, it creates two 3/2 Warriors, then goes to the
/// graveyard front face up.
#[test]
fn invasion_of_kylem_defeated_casts_valors_reach_tag_team() {
    let s = Scenario::new()
        .battlefield(P0, &[INVASION_OF_KYLEM_VALORS_REACH_TAG_TEAM])
        .permanent(P0, dragon())
        .permanent(P0, dragon())
        .permanent(P0, dragon())
        .step(Step::DeclareAttackers)
        .build();
    let b = s
        .find_on_battlefield(P0, &INVASION_OF_KYLEM_VALORS_REACH_TAG_TEAM)
        .unwrap();
    let dragons: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.oracle_id.as_ref() == Some(&DRAGON))
        .map(|o| o.id)
        .collect();
    let s = attack_at(
        &s,
        &dragons
            .iter()
            .map(|d| (*d, AttackTarget::Battle(b)))
            .collect::<Vec<_>>(),
    );
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    let card = exiled(&s, &INVASION_OF_KYLEM_VALORS_REACH_TAG_TEAM);
    let s = cast_from(&s, P0, card, vec![], free()).unwrap();
    let s = resolve_top(&s);
    let warriors = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Warrior Token")
        .count();
    assert_eq!(warriors, 2);
    let in_graveyard = *s.player(P0).graveyard.last().unwrap();
    assert_eq!(face_name(&s, in_graveyard), "Invasion of Kylem");
}

/// The Warrior token: "Whenever this creature and at least one other
/// creature token attack, put a +1/+1 counter on this creature."
#[test]
fn valors_reach_warriors_grow_attacking_together() {
    let warrior = cards::token(&cards::token_ids::WARRIOR_3_2_WHITE_RED).unwrap();
    let s = Scenario::new()
        .permanent(P0, warrior.clone())
        .permanent(P0, warrior)
        .step(Step::DeclareAttackers)
        .build();
    let ws: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Warrior Token")
        .map(|o| o.id)
        .collect();
    let s = attack(&s, P0, &ws, P1);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    for w in ws {
        assert_eq!(s.power(w), Some(4));
    }
}

/// Zurgo and Ojutai: "Whenever one or more Dragons you control deal combat
/// damage to a player or battle, look at the top three cards of your
/// library. Put one of them into your hand and the rest on the bottom of
/// your library in any order. You may return one of those Dragons to its
/// owner's hand." Once for the player, once for the battle; "those
/// Dragons" are the ones that dealt that damage.
#[test]
fn zurgo_and_ojutai_triggers_per_player_or_battle_and_returns_one_of_those_dragons() {
    let s = Scenario::new()
        .battlefield(P0, &[ZURGO_AND_OJUTAI])
        .battlefield(P0, &[INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER])
        .permanent(P0, dragon())
        .library(P0, &[ISLAND, FOREST, MOUNTAIN, PLAINS, SWAMP, ISLAND])
        .step(Step::DeclareAttackers)
        .build();
    let zurgo = s.find_on_battlefield(P0, &ZURGO_AND_OJUTAI).unwrap();
    let d = s.find_on_battlefield(P0, &DRAGON).unwrap();
    let b = s
        .find_on_battlefield(P0, &INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER)
        .unwrap();
    let s = attack_at(
        &s,
        &[
            (zurgo, AttackTarget::Player(P1)),
            (d, AttackTarget::Battle(b)),
        ],
    );
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.stack.len(), 2, "one trigger per recipient");
    // The top trigger: whichever, look at three, take one.
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected to choose a card, got {:?}", s.pending);
    };
    assert_eq!(candidates.len(), 3);
    let s = choose(&s, P0, vec![candidates[0]]);
    let s = match s.pending.clone() {
        Some(Decision::EffectChoice {
            choice: EffectChoice::OrderCards { cards, .. },
            ..
        }) => choose(&s, P0, cards),
        _ => s,
    };
    // "You may return one of those Dragons": only the one that dealt this
    // damage, so there's nothing to choose between (two would be asked).
    let s = option(&s, P0, 1);
    assert!(s.pending.is_none(), "one Dragon only: {:?}", s.pending);
    let gone: Vec<ObjectId> = [zurgo, d]
        .into_iter()
        .filter(|id| s.object(*id).is_none_or(|o| !o.is_on_battlefield()))
        .collect();
    assert_eq!(gone.len(), 1, "exactly one of the Dragons returned");
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Zurgo and Ojutai: "has hexproof as long as it entered this turn."
#[test]
fn zurgo_and_ojutai_has_hexproof_the_turn_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[ZURGO_AND_OJUTAI])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = try_cast(&s, P0, &ZURGO_AND_OJUTAI, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    let z = s.find_on_battlefield(P0, &ZURGO_AND_OJUTAI).unwrap();
    assert!(s.has_keyword(z, Keyword::Hexproof));
    let s = Scenario::new().battlefield(P0, &[ZURGO_AND_OJUTAI]).build();
    let z = s.find_on_battlefield(P0, &ZURGO_AND_OJUTAI).unwrap();
    assert!(!s.has_keyword(z, Keyword::Hexproof));
}

/// Mutagen Connoisseur: "This creature gets +1/+0 for each transformed
/// permanent you control." A transformed Incubator token counts; one with
/// its front face up doesn't.
#[test]
fn mutagen_connoisseur_counts_transformed_permanents() {
    let s = Scenario::new()
        .battlefield(P0, &[MUTAGEN_CONNOISSEUR])
        .hand(P0, &[EYES_OF_GITAXIAS])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let me = s.find_on_battlefield(P0, &MUTAGEN_CONNOISSEUR).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EYES_OF_GITAXIAS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.characteristics(me).unwrap().power, Some(0));
    let incubator = s.find_on_battlefield_named(P0, "Incubator Token").unwrap();
    let s = resolve_top(&activate(&s, P0, incubator, 0, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.characteristics(me).unwrap().power, Some(1));
}

/// Mirror-Shield Hoplite: "Whenever a creature you control becomes the
/// target of a backup ability, copy that ability. You may choose new
/// targets for the copy." — Boon-Bringer Valkyrie backs up two creatures.
#[test]
fn mirror_shield_hoplite_copies_a_backup_ability() {
    let s = Scenario::new()
        .battlefield(P0, &[MIRROR_SHIELD_HOPLITE, GRIZZLY_BEARS])
        .hand(P0, &[BOON_BRINGER_VALKYRIE])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let hoplite = s.find_on_battlefield(P0, &MIRROR_SHIELD_HOPLITE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BOON_BRINGER_VALKYRIE,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(hoplite)]);
    let s = resolve_top(&resolve_top(&s));
    for id in [bears, hoplite] {
        assert_eq!(
            s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne),
            1
        );
        assert!(s.has_keyword(id, Keyword::Lifelink));
    }
}

/// Omnath, Locus of All, at the beginning of your first main phase, with
/// `top` on top of your library: its trigger resolved up to the decision.
fn omnath_reveals(top: &OracleId) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[OMNATH_LOCUS_OF_ALL])
        .library(P0, &[top.clone(), ISLAND])
        .step(Step::Upkeep)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && !s.stack.is_empty()
    });
    resolve_top(&s)
}

/// Omnath: "You may reveal that card if it has three or more colored mana
/// symbols in its mana cost. If you do, add three mana in any combination
/// of its colors and put it into your hand." Ghired ({R}{G}{W}): the mana
/// may be red, green or white; unspent, it becomes black.
#[test]
fn omnath_reveals_a_three_symbol_card_for_three_mana_of_its_colors() {
    let s = omnath_reveals(&GHIRED_MIRROR_OF_THE_WILDS);
    let s = option(&s, P0, 1);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::HybridMana { options, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected a mana choice: {:?}", s.pending)
    };
    assert_eq!(
        options,
        &vec![ManaType::White, ManaType::Red, ManaType::Green]
    );
    let s = option(&option(&option(&s, P0, 1), P0, 2), P0, 2);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 2);
    assert!(s.find_in_hand(P0, &GHIRED_MIRROR_OF_THE_WILDS).is_some());
    // "If you would lose unspent mana, that mana becomes black instead."
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Black), 3);
}

/// Omnath: a card with fewer than three colored mana symbols can't be
/// revealed; it goes to your hand all the same.
#[test]
fn omnath_puts_a_card_with_fewer_symbols_into_your_hand() {
    let s = omnath_reveals(&BEAR_CUB);
    assert!(s.pending.is_none(), "no reveal offered: {:?}", s.pending);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

/// Invasion of Alara cast, its enters trigger resolved up to the free cast:
/// the library exiles Forest, Serra Angel (mana value 5), Grizzly Bears,
/// Forest and Lightning Bolt, stopping at the second nonland card with mana
/// value 4 or less; Savannah Lions stays.
fn alara_exiles() -> GameState {
    let mut scenario = Scenario::new()
        .hand(P0, &[INVASION_OF_ALARA_AWAKEN_THE_MAELSTROM])
        .library(
            P0,
            &[
                FOREST,
                SERRA_ANGEL,
                GRIZZLY_BEARS,
                FOREST,
                LIGHTNING_BOLT,
                SAVANNAH_LIONS,
            ],
        );
    for m in [
        ManaType::White,
        ManaType::Blue,
        ManaType::Black,
        ManaType::Red,
        ManaType::Green,
    ] {
        scenario = scenario.mana(P0, m, 1);
    }
    let s = scenario.build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INVASION_OF_ALARA_AWAKEN_THE_MAELSTROM,
        vec![],
        Payment::from_pool(),
    ));
    resolve_top(&s)
}

/// Invasion of Alara: "You may cast one of those two cards without paying
/// its mana cost. Put one of them into your hand. Then put the other cards
/// exiled this way on the bottom of your library in a random order."
/// Casting the Bolt puts the Bears into your hand.
#[test]
fn invasion_of_alara_casts_one_and_puts_the_other_into_your_hand() {
    let s = alara_exiles();
    assert_eq!(s.exile.len(), 5);
    assert_eq!(s.player(P0).library.len(), 1);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let s = cast_from(&s, P0, bolt, vec![Target::Player(P1)], free()).unwrap();
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![exiled(&s, &GRIZZLY_BEARS)])
    } else {
        s
    };
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.exile.is_empty());
    assert_eq!(s.player(P0).library.len(), 4, "Lions, then three below");
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
}

/// Invasion of Alara: casting neither, one of the two goes to your hand and
/// the other stays in exile.
#[test]
fn invasion_of_alara_without_a_cast_leaves_one_in_exile() {
    let s = alara_exiles();
    let s = option(&s, P0, 0);
    let s = choose(&s, P0, vec![exiled(&s, &LIGHTNING_BOLT)]);
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    assert_eq!(s.exile.len(), 1);
    exiled(&s, &GRIZZLY_BEARS);
    assert_eq!(s.player(P0).library.len(), 4);
}

/// Awaken the Maelstrom: "Target player draws two cards. You may put an
/// artifact card from your hand onto the battlefield. Create a token
/// that's a copy of a permanent you control. Distribute three +1/+1
/// counters among one, two, or three creatures you control. Destroy target
/// permanent an opponent controls." It's all colors.
#[test]
fn awaken_the_maelstrom_does_it_all() {
    let giant = CardDefinition::creature(
        OracleId::from_static("test-mom-giant"),
        "Test Giant",
        "{4}",
        &["Giant"],
        7,
        7,
    );
    let s = Scenario::new()
        .battlefield(
            P0,
            &[INVASION_OF_ALARA_AWAKEN_THE_MAELSTROM, SAVANNAH_LIONS],
        )
        .permanent(P0, giant)
        .hand(P0, &[ORNITHOPTER])
        .battlefield(P1, &[SERRA_ANGEL])
        .library(P0, &[FOREST, FOREST])
        .step(Step::DeclareAttackers)
        .build();
    let b = s
        .find_on_battlefield(P0, &INVASION_OF_ALARA_AWAKEN_THE_MAELSTROM)
        .unwrap();
    let giant = s.find_on_battlefield_named(P0, "Test Giant").unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = attack_at(&s, &[(giant, AttackTarget::Battle(b))]);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    let card = exiled(&s, &INVASION_OF_ALARA_AWAKEN_THE_MAELSTROM);
    let s = cast_from(
        &s,
        P0,
        card,
        vec![Target::Player(P0), Target::Object(angel)],
        free(),
    )
    .unwrap();
    let spell = spell_at(&s, 0);
    assert_eq!(s.characteristics(spell).unwrap().colors.len(), 5);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 3, "Ornithopter and two Forests");
    // The Ornithopter onto the battlefield.
    let thopter = s.find_in_hand(P0, &ORNITHOPTER).unwrap();
    let s = choose(&s, P0, vec![thopter]);
    let thopter = s.find_on_battlefield(P0, &ORNITHOPTER).unwrap();
    // A copy of the Lions.
    let s = choose(&s, P0, vec![lions]);
    let copies = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Savannah Lions")
        .count();
    assert_eq!(copies, 2);
    // Two counters on the Giant, one on the Ornithopter.
    let s = choose(&s, P0, vec![giant, giant, thopter]);
    assert_eq!(
        s.object(giant)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2
    );
    assert_eq!(
        s.object(thopter)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    assert!(s.object(angel).is_none(), "the Angel is destroyed");
}

/// Quintorius, Loremaster: "At the beginning of your end step, exile target
/// noncreature, nonland card from your graveyard. Create a 3/2 red and
/// white Spirit creature token." Then "{1}{R}{W}, {T}, Sacrifice a Spirit:
/// Choose target card exiled with Quintorius. You may cast that card this
/// turn without paying its mana cost. If that spell would be put into a
/// graveyard, put it on the bottom of its owner's library instead."
#[test]
fn quintorius_exiles_a_card_and_recasts_it_to_the_bottom_of_the_library() {
    let s = Scenario::new()
        .battlefield(P0, &[QUINTORIUS_LOREMASTER])
        .graveyard(P0, &[LIGHTNING_BOLT, BEAR_CUB])
        .library(P0, &[FOREST, FOREST, FOREST])
        .library(P1, &[FOREST, FOREST, FOREST])
        .step(Step::PostcombatMain)
        .build();
    let quintorius = s.find_on_battlefield(P0, &QUINTORIUS_LOREMASTER).unwrap();
    let s = advance_until(&s, |s| s.pending.is_some() || !s.stack.is_empty());
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(cub)],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a creature card can't be chosen"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bolt)]));
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let spirit = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Spirit Token")
        .map(|o| o.id)
        .unwrap();
    assert_eq!(s.power(spirit), Some(3));
    // The next turn of P0's, at sorcery speed with priority.
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::White, 1)
        .add_to(&s);
    let ability = ability_index(&s, quintorius, "Sacrifice a Spirit");
    let s = activate(
        &s,
        P0,
        quintorius,
        ability,
        vec![Target::Object(bolt)],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(spirit)],
            ..Payment::from_pool()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    let s = resolve_top(&cast_from(&s, P0, bolt, vec![Target::Player(P1)], free()).unwrap());
    assert_eq!(s.player(P1).life, 17);
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_none());
    let bottom = *s.player(P0).library.last().unwrap();
    assert_eq!(s.object(bottom).unwrap().card.name, "Lightning Bolt");
}

/// Drana and Linvala: "Activated abilities of creatures your opponents
/// control can't be activated. Drana and Linvala has all activated
/// abilities of all creatures your opponents control. You may spend mana as
/// though it were mana of any color to activate those abilities."
#[test]
fn drana_and_linvala_takes_the_opponents_activated_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[DRANA_AND_LINVALA, PLAINS])
        .battlefield(P1, &[SHIVAN_DRAGON, LLANOWAR_ELVES])
        .build();
    let drana = s.find_on_battlefield(P0, &DRANA_AND_LINVALA).unwrap();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    assert!(
        activate_for_mana(&s, P1, elves, 0, Payment::default(), ManaType::Green).is_err(),
        "not even a mana ability"
    );
    // The Dragon's firebreathing, paid with a Plains's white mana.
    let pump = ability_index(&s, drana, "+1/+0");
    assert!(queries::can_activate(&s, P0, drana, pump));
    let action = queries::auto_payment(&s, &GameAction::activate(P0, drana, pump).build()).unwrap();
    let s = resolve_top(&act(&s, action));
    assert_eq!(s.power(drana), Some(4));
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn token_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.battlefield
        .iter()
        .copied()
        .filter(|id| {
            let o = s.object(*id).unwrap();
            o.controller == p && o.card.name == name
        })
        .collect()
}

fn defense(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::defense())
}

const SHOCK: OracleId = OracleId::from_static("test-mom-m-shock");

/// "Test Shock" {0}: deals 2 damage to any target.
fn shock() -> CardDefinition {
    CardDefinition::instant(SHOCK, "Test Shock", "{0}").spell(
        vec![TargetSpec::any_target()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: Amount::Fixed(2),
        },
    )
}

const GROW: OracleId = OracleId::from_static("test-mom-m-grow");

/// "Test Grow" {0}: put a +1/+1 counter on target creature.
fn grow() -> CardDefinition {
    CardDefinition::instant(GROW, "Test Grow", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::PutCounters {
            on: Objects::Target(0),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
        },
    )
}

const TWO_DROP: OracleId = OracleId::from_static("test-mom-m-twodrop");

/// A {1}{R} instant (mana value 2) with no effect.
fn two_drop() -> CardDefinition {
    CardDefinition::instant(TWO_DROP, "Test Two Drop", "{1}{R}").spell(vec![], Effect::gain_life(1))
}

/// Baral and Kari Zev: "Whenever you cast your first instant or sorcery
/// spell each turn, you may cast a spell with lesser mana value that shares a
/// card type with it from your hand without paying its mana cost. If you
/// don't, create First Mate Ragavan, a legendary 2/1 red Monkey Pirate
/// creature token. It gains haste until end of turn."
#[test]
fn baral_and_kari_zev_casts_a_cheaper_spell_of_the_same_type_free() {
    let s = Scenario::new()
        .battlefield(P0, &[BARAL_AND_KARI_ZEV])
        .card_in_hand(P0, two_drop())
        .hand(P0, &[LIGHTNING_BOLT, LLANOWAR_ELVES])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = cast(&s, P0, &TWO_DROP, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    // Only the Bolt qualifies: the Elves share no type with the instant.
    let elves = s.find_in_hand(P0, &LLANOWAR_ELVES).unwrap();
    assert!(cast_from(&s, P0, elves, vec![], free()).is_err());
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = cast_from(&s, P0, bolt, vec![Target::Player(P1)], free()).unwrap();
    assert!(token_named(&s, P0, "First Mate Ragavan").is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
}

#[test]
fn baral_and_kari_zev_makes_a_hasty_ragavan_if_you_dont_cast() {
    let s = Scenario::new()
        .battlefield(P0, &[BARAL_AND_KARI_ZEV])
        .card_in_hand(P0, two_drop())
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = cast(&s, P0, &TWO_DROP, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    let ragavan = token_named(&s, P0, "First Mate Ragavan");
    assert_eq!(ragavan.len(), 1);
    assert!(s.has_keyword(ragavan[0], Keyword::Haste));
    assert_eq!(
        (s.power(ragavan[0]), s.toughness(ragavan[0])),
        (Some(2), Some(1))
    );
}

#[test]
fn baral_and_kari_zev_makes_ragavan_with_nothing_to_cast_and_only_triggers_once() {
    let s = Scenario::new()
        .battlefield(P0, &[BARAL_AND_KARI_ZEV])
        .card_in_hand(P0, two_drop())
        .card_in_hand(P0, two_drop())
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = cast(&s, P0, &TWO_DROP, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert_eq!(token_named(&s, P0, "First Mate Ragavan").len(), 1);
    // A second instant this turn isn't the first.
    let s = resolve_top(&s);
    let s = cast(&s, P0, &TWO_DROP, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "no trigger");
}

/// Borborygmos and Fblthp: "Whenever Borborygmos and Fblthp enters or
/// attacks, draw a card, then you may discard any number of land cards. When
/// you discard one or more cards this way, Borborygmos and Fblthp deals twice
/// that much damage to target creature. {1}{U}: Put Borborygmos and Fblthp
/// into its owner's library third from the top."
#[test]
fn borborygmos_and_fblthp_discards_lands_for_double_damage() {
    let s = Scenario::new()
        .hand(
            P0,
            &[BORBORYGMOS_AND_FBLTHP, FOREST, MOUNTAIN, GRIZZLY_BEARS],
        )
        .library(P0, &[ISLAND])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BORBORYGMOS_AND_FBLTHP,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    // Drew the Island: three lands in hand now; discard two.
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let mountain = s.find_in_hand(P0, &MOUNTAIN).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bears]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "land cards only"
    );
    let s = choose(&s, P0, vec![forest, mountain]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    // Twice two: 4 damage kills the 4/4 Angel.
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
}

#[test]
fn borborygmos_and_fblthp_deals_no_damage_if_nothing_is_discarded() {
    let s = Scenario::new()
        .hand(P0, &[BORBORYGMOS_AND_FBLTHP, GRIZZLY_BEARS])
        .library(P0, &[ISLAND])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BORBORYGMOS_AND_FBLTHP,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![]);
    assert!(s.stack.is_empty() && s.pending.is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

#[test]
fn borborygmos_and_fblthp_sinks_itself_third_from_the_top() {
    let s = Scenario::new()
        .battlefield(P0, &[BORBORYGMOS_AND_FBLTHP])
        .library(P0, &[FOREST, MOUNTAIN, ISLAND, SWAMP])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let b = s.find_on_battlefield(P0, &BORBORYGMOS_AND_FBLTHP).unwrap();
    let i = ability_index(&s, b, "third from the top");
    let s = resolve_top(&activate(&s, P0, b, i, vec![], Payment::from_pool()).unwrap());
    let third = s.player(P0).library[2];
    assert_eq!(
        s.object(third).unwrap().card.oracle_id,
        Some(BORBORYGMOS_AND_FBLTHP)
    );
}

/// Botanical Brawler: "Trample. This creature enters with two +1/+1 counters
/// on it. Whenever one or more +1/+1 counters are put on another permanent
/// you control, if it's the first time +1/+1 counters have been put on that
/// permanent this turn, put a +1/+1 counter on this creature."
#[test]
fn botanical_brawler_grows_the_first_time_counters_land_on_each_other_permanent() {
    let s = Scenario::new()
        .hand(P0, &[BOTANICAL_BRAWLER])
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .card_in_hand(P0, grow())
        .card_in_hand(P0, grow())
        .card_in_hand(P0, grow())
        .card_in_hand(P0, grow())
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BOTANICAL_BRAWLER,
        vec![],
        Payment::from_pool(),
    ));
    let brawler = s.find_on_battlefield(P0, &BOTANICAL_BRAWLER).unwrap();
    assert_eq!(plus_counters(&s, brawler), 2);
    assert!(s.has_keyword(brawler, Keyword::Trample));
    let put = |s: &GameState, target: ObjectId| {
        let s = cast(
            s,
            P0,
            &GROW,
            vec![Target::Object(target)],
            Payment::from_pool(),
        );
        resolve_top(&resolve_top(&s))
    };
    let s = put(&s, bears);
    assert_eq!(plus_counters(&s, brawler), 3, "first time on the Bears");
    let s = put(&s, bears);
    assert_eq!(plus_counters(&s, brawler), 3, "second time on the Bears");
    let s = put(&s, cub);
    assert_eq!(plus_counters(&s, brawler), 4, "first time on the Cub");
    let s = put(&s, brawler);
    assert_eq!(
        plus_counters(&s, brawler),
        5,
        "its own counters don't trigger it"
    );
}

/// Djeru and Hazoret: "As long as you have one or fewer cards in hand, Djeru
/// and Hazoret has vigilance and haste. Whenever Djeru and Hazoret attacks,
/// look at the top six cards of your library. You may exile a legendary
/// creature card from among them. Put the rest on the bottom of your library
/// in a random order. Until end of turn, you may cast the exiled card
/// without paying its mana cost."
#[test]
fn djeru_and_hazoret_has_vigilance_and_haste_with_a_near_empty_hand() {
    let kw = |hand: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[DJERU_AND_HAZORET])
            .hand(P0, hand)
            .build();
        let d = s.find_on_battlefield(P0, &DJERU_AND_HAZORET).unwrap();
        (
            s.has_keyword(d, Keyword::Vigilance),
            s.has_keyword(d, Keyword::Haste),
        )
    };
    assert_eq!(kw(&[]), (true, true));
    assert_eq!(kw(&[FOREST]), (true, true));
    assert_eq!(kw(&[FOREST, FOREST]), (false, false));
}

#[test]
fn djeru_and_hazoret_exiles_a_legendary_creature_from_the_top_six_and_casts_it_free() {
    let s = Scenario::new()
        .battlefield(P0, &[DJERU_AND_HAZORET])
        .library(
            P0,
            &[
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                BEAR_CUB,
                BARAL_AND_KARI_ZEV,
                FOREST,
                FOREST,
                MOUNTAIN,
            ],
        )
        .step(Step::DeclareAttackers)
        .build();
    let d = s.find_on_battlefield(P0, &DJERU_AND_HAZORET).unwrap();
    let s = attack(&s, P0, &[d], P1);
    let s = resolve_top(&s);
    let baral = find_in_library(&s, P0, &BARAL_AND_KARI_ZEV).unwrap();
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bears]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "only a legendary creature card"
    );
    let s = choose(&s, P0, vec![baral]);
    assert_eq!(s.player(P0).library.len(), 6);
    let baral = exiled(&s, &BARAL_AND_KARI_ZEV);
    // Creature spells are cast at sorcery speed: not now, in combat...
    assert!(cast_from(&s, P0, baral, vec![], free()).is_err());
    // ...but the postcombat main phase.
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && s.priority.is_some()
    });
    let s = resolve_top(&cast_from(&s, P0, baral, vec![], free()).unwrap());
    assert!(s.find_on_battlefield(P0, &BARAL_AND_KARI_ZEV).is_some());
}

/// Elvish Vatkeeper: "When this creature enters, incubate 2. {5}: Transform
/// target Incubator token you control. Double the number of +1/+1 counters on
/// it."
#[test]
fn elvish_vatkeeper_incubates_then_transforms_and_doubles() {
    let s = Scenario::new()
        .hand(P0, &[ELVISH_VATKEEPER])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ELVISH_VATKEEPER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let incubator = s.find_on_battlefield_named(P0, "Incubator Token").unwrap();
    assert_eq!(plus_counters(&s, incubator), 2);
}

#[test]
fn elvish_vatkeeper_transform_ability_doubles_an_incubators_counters() {
    let s = Scenario::new()
        .hand(P0, &[ELVISH_VATKEEPER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &ELVISH_VATKEEPER,
        vec![],
        Payment::from_pool(),
    )));
    let incubator = s.find_on_battlefield_named(P0, "Incubator Token").unwrap();
    let vatkeeper = s.find_on_battlefield(P0, &ELVISH_VATKEEPER).unwrap();
    let i = ability_index(&s, vatkeeper, "Transform target Incubator");
    assert!(
        activate(
            &s,
            P0,
            vatkeeper,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "an Incubator token"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            vatkeeper,
            i,
            vec![Target::Object(incubator)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(plus_counters(&s, incubator), 4);
    assert!(s.characteristics(incubator).unwrap().is_creature());
}

/// Errant and Giada: "Flash. Flying. You may look at the top card of your
/// library any time. You may cast spells with flash or flying from the top
/// of your library."
#[test]
fn errant_and_giada_casts_flash_and_flying_spells_from_the_top() {
    let build = |top: OracleId| {
        Scenario::new()
            .battlefield(P0, &[ERRANT_AND_GIADA])
            .library(P0, &[top, FOREST])
            .mana(P0, ManaType::White, 4)
            .mana(P0, ManaType::Colorless, 4)
            .build()
    };
    let try_top = |top: OracleId| {
        let s = build(top);
        let card = s.player(P0).library[0];
        cast_from(&s, P0, card, vec![], Payment::from_pool()).is_ok()
    };
    assert!(try_top(SERRA_ANGEL), "flying");
    assert!(!try_top(GRIZZLY_BEARS), "no flash or flying");
}

/// Glissa, Herald of Predation: "At the beginning of combat on your turn,
/// choose one — • Incubate 2 twice. • Transform all Incubator tokens you
/// control. • Phyrexians you control gain first strike and deathtouch until
/// end of turn."
#[test]
fn glissa_incubates_twice_at_the_beginning_of_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[GLISSA_HERALD_OF_PREDATION])
        .build();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerMode { .. }))
    });
    let s = option(&s, P0, 0);
    let s = resolve_top(&s);
    let incubators = token_named(&s, P0, "Incubator Token");
    assert_eq!(incubators.len(), 2);
    for i in incubators {
        assert_eq!(plus_counters(&s, i), 2);
    }
}

#[test]
fn glissa_transforms_incubators_or_gives_phyrexians_first_strike_and_deathtouch() {
    let build = || {
        Scenario::new()
            .battlefield(
                P0,
                &[GLISSA_HERALD_OF_PREDATION, ELVISH_VATKEEPER, GRIZZLY_BEARS],
            )
            .build()
    };
    let s = build();
    let glissa = s
        .find_on_battlefield(P0, &GLISSA_HERALD_OF_PREDATION)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let vat = s.find_on_battlefield(P0, &ELVISH_VATKEEPER).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerMode { .. }))
    });
    let s = resolve_top(&option(&s, P0, 2));
    for p in [glissa, vat] {
        assert!(s.has_keyword(p, Keyword::FirstStrike));
        assert!(s.has_keyword(p, Keyword::Deathtouch));
    }
    assert!(
        !s.has_keyword(bears, Keyword::Deathtouch),
        "not a Phyrexian"
    );
}

/// Ghalta and Mavren: "Whenever you attack, choose one — • Create a tapped
/// and attacking X/X green Dinosaur creature token with trample, where X is
/// the greatest power among other attacking creatures. • Create X 1/1 white
/// Vampire creature tokens with lifelink, where X is the number of other
/// attacking creatures."
#[test]
fn ghalta_and_mavren_makes_an_attacking_dinosaur_or_vampires() {
    for mode in [0, 1] {
        let s = Scenario::new()
            .battlefield(P0, &[GHALTA_AND_MAVREN, SERRA_ANGEL, GRIZZLY_BEARS])
            .build();
        let attackers: Vec<ObjectId> = s.permanents().map(|o| o.id).collect();
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let s = attack(&s, P0, &attackers, P1);
        assert!(matches!(s.pending, Some(Decision::TriggerMode { .. })));
        let s = resolve_top(&option(&s, P0, mode));
        if mode == 0 {
            let dinos = token_named(&s, P0, "Dinosaur Token");
            assert_eq!(dinos.len(), 1);
            let dino = dinos[0];
            // The greatest power among the others: Serra Angel's 4, not
            // Ghalta's 12.
            assert_eq!((s.power(dino), s.toughness(dino)), (Some(4), Some(4)));
            assert!(s.has_keyword(dino, Keyword::Trample));
            let o = s.object(dino).unwrap();
            assert!(o.tapped && o.attacking.is_some());
        } else {
            let vampires = token_named(&s, P0, "Vampire Token");
            assert_eq!(vampires.len(), 2, "two other attacking creatures");
            assert!(
                vampires
                    .iter()
                    .all(|v| s.has_keyword(*v, Keyword::Lifelink))
            );
            assert!(
                vampires
                    .iter()
                    .all(|v| s.object(*v).unwrap().attacking.is_none())
            );
        }
    }
}

/// Halo Forager: "Flying. When this creature enters, you may pay {X}. When you
/// do, you may cast target instant or sorcery card with mana value X from a
/// graveyard without paying its mana cost. If that spell would be put into a
/// graveyard, exile it instead."
#[test]
fn halo_forager_casts_an_instant_with_mana_value_x_from_a_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[HALO_FORAGER])
        .graveyard(P1, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bolt = s.find_in_graveyard(P1, &LIGHTNING_BOLT).unwrap();
    let s = resolve_top(&cast(&s, P0, &HALO_FORAGER, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    // Pay X = 1.
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Object(bolt)]);
    let s = resolve_top(&s);
    let bolt = exiled_or_stack_bolt(&s);
    let s = cast_from(&s, P0, bolt, vec![Target::Player(P1)], free()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
    assert!(
        s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_none()
            && s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_none(),
        "exiled instead of going to a graveyard"
    );
}

fn exiled_or_stack_bolt(s: &GameState) -> ObjectId {
    s.find_in_graveyard(P1, &LIGHTNING_BOLT)
        .unwrap_or_else(|| exiled(s, &LIGHTNING_BOLT))
}

/// Hidetsugu and Kairi: "Flying. When Hidetsugu and Kairi enters, draw three
/// cards, then put two cards from your hand on top of your library in any
/// order."
#[test]
fn hidetsugu_and_kairi_draws_three_and_puts_two_back() {
    let s = Scenario::new()
        .hand(P0, &[HIDETSUGU_AND_KAIRI])
        .library(P0, &[FOREST, MOUNTAIN, ISLAND, SWAMP])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HIDETSUGU_AND_KAIRI,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 3);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let mountain = s.find_in_hand(P0, &MOUNTAIN).unwrap();
    let s = choose(&s, P0, vec![forest, mountain]);
    let s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
        choose(&s, P0, vec![forest, mountain])
    } else {
        s
    };
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).library.len(), 3);
    let at = |i: usize| {
        s.object(s.player(P0).library[i])
            .unwrap()
            .card
            .oracle_id
            .clone()
    };
    assert_eq!(at(0), Some(FOREST));
    assert_eq!(at(1), Some(MOUNTAIN));
}

/// Hidetsugu and Kairi: "When Hidetsugu and Kairi dies, exile the top card of
/// your library. Target opponent loses life equal to its mana value. If it's
/// an instant or sorcery card, you may cast it without paying its mana
/// cost."
#[test]
fn hidetsugu_and_kairi_dying_drains_for_the_exiled_cards_mana_value() {
    let s = Scenario::new()
        .battlefield(P0, &[HIDETSUGU_AND_KAIRI])
        .library(P0, &[LIGHTNING_BOLT, FOREST])
        .card_in_hand(P0, shock())
        .card_in_hand(P0, shock())
        .build();
    let h = s.find_on_battlefield(P0, &HIDETSUGU_AND_KAIRI).unwrap();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(h)],
        Payment::from_pool(),
    );
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(h)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19, "the Bolt's mana value, 1");
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let s = cast_from(&s, P0, bolt, vec![Target::Player(P1)], free()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 16);
}

/// Inga and Esika: "Creatures you control have vigilance and '{T}: Add one
/// mana of any color. Spend this mana only to cast a creature spell.'
/// Whenever you cast a creature spell, if three or more mana from creatures
/// was spent to cast it, draw a card."
#[test]
fn inga_and_esika_gives_creatures_vigilance_and_restricted_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[INGA_AND_ESIKA, GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(bears, Keyword::Vigilance));
    let i = s
        .abilities_of(bears)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let s = activate_for_mana(&s, P0, bears, i, Payment::default(), ManaType::Green).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
}

#[test]
fn inga_and_esika_draws_for_three_mana_from_creatures() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[INGA_AND_ESIKA, GRIZZLY_BEARS, BEAR_CUB, LLANOWAR_ELVES],
        )
        .hand(P0, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .library(P0, &[FOREST, MOUNTAIN])
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let mana_index = |s: &GameState, c: ObjectId| {
        s.abilities_of(c)
            .iter()
            .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
            .unwrap()
    };
    let mut s = s;
    for c in [bears, cub, elves] {
        let idx = mana_index(&s, c);
        s = activate_for_mana(&s, P0, c, idx, Payment::default(), ManaType::White).unwrap();
    }
    let s = cast(&s, P0, &SERRA_ANGEL, vec![], Payment::from_pool());
    // The trigger is above the spell.
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Joyful Stormsculptor: "When this creature enters, create two 1/1 blue and
/// red Elemental creature tokens. Whenever you cast a spell that has convoke,
/// this creature deals 1 damage to each opponent and each battle they
/// protect."
#[test]
fn joyful_stormsculptor_makes_elementals_and_pings_on_convoke_spells() {
    let s = Scenario::new()
        .hand(P0, &[JOYFUL_STORMSCULPTOR])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &JOYFUL_STORMSCULPTOR,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(token_named(&s, P0, "Elemental Token").len(), 2);

    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                JOYFUL_STORMSCULPTOR,
                INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER,
            ],
        )
        .battlefield(P1, &[INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER])
        .hand(P0, &[SIEGE_WURM, LIGHTNING_BOLT])
        .mana(P0, ManaType::Colorless, 5)
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let mine = s
        .find_on_battlefield(P0, &INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER)
        .unwrap();
    let theirs = s
        .find_on_battlefield(P1, &INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER)
        .unwrap();
    let (mine_before, theirs_before) = (defense(&s, mine), defense(&s, theirs));
    // A spell without convoke doesn't trigger it.
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
    // Siege Wurm has convoke: 1 damage to each opponent and each battle
    // they protect (the Siege you control, not the one they control).
    let s = cast(&s, P0, &SIEGE_WURM, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(defense(&s, mine), mine_before - 1);
    assert_eq!(defense(&s, theirs), theirs_before);
}

/// Kogla and Yidaro: "When Kogla and Yidaro enters, choose one — • It gains
/// trample and haste until end of turn. • It fights target creature you don't
/// control."
#[test]
fn kogla_and_yidaro_gains_trample_and_haste_or_fights() {
    let s = Scenario::new()
        .hand(P0, &[KOGLA_AND_YIDARO])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s1 = resolve_top(&cast(
        &s,
        P0,
        &KOGLA_AND_YIDARO,
        vec![],
        Payment::from_pool(),
    ));
    let s1 = resolve_top(&option(&s1, P0, 0));
    let kogla = s1.find_on_battlefield(P0, &KOGLA_AND_YIDARO).unwrap();
    assert!(s1.has_keyword(kogla, Keyword::Trample));
    assert!(s1.has_keyword(kogla, Keyword::Haste));
    let s2 = resolve_top(&cast(
        &s,
        P0,
        &KOGLA_AND_YIDARO,
        vec![],
        Payment::from_pool(),
    ));
    let s2 = option(&s2, P0, 1);
    let s2 = resolve_top(&choose_targets(&s2, P0, vec![Target::Object(angel)]));
    assert!(s2.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
}

/// Kogla and Yidaro: "{2}{R}{G}, Discard this card: Destroy up to one target
/// artifact or enchantment. Shuffle this card into your library from your
/// graveyard, then draw a card."
#[test]
fn kogla_and_yidaro_discards_itself_to_destroy_and_reshuffle() {
    let s = Scenario::new()
        .hand(P0, &[KOGLA_AND_YIDARO])
        .battlefield(P1, &[ORNITHOPTER])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let kogla = s.find_in_hand(P0, &KOGLA_AND_YIDARO).unwrap();
    let thopter = s.find_on_battlefield(P1, &ORNITHOPTER).unwrap();
    let i = ability_index(&s, kogla, "Discard this card");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            kogla,
            i,
            vec![Target::Object(thopter)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &ORNITHOPTER).is_none());
    assert!(s.find_in_graveyard(P0, &KOGLA_AND_YIDARO).is_none());
    assert!(
        find_in_library(&s, P0, &KOGLA_AND_YIDARO).is_some()
            || s.find_in_hand(P0, &KOGLA_AND_YIDARO).is_some()
    );
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Kroxa and Kunoros: "Vigilance, menace, lifelink. Whenever Kroxa and
/// Kunoros enters or attacks, you may exile five cards from your graveyard.
/// When you do, return target creature card from your graveyard to the
/// battlefield."
#[test]
fn kroxa_and_kunoros_exiles_five_to_reanimate() {
    let s = Scenario::new()
        .hand(P0, &[KROXA_AND_KUNOROS])
        .graveyard(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST, SERRA_ANGEL])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KROXA_AND_KUNOROS,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let forests: Vec<ObjectId> = s
        .player(P0)
        .graveyard
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(&FOREST))
        .collect();
    let s = pay(
        &s,
        P0,
        Some(Payment {
            additional: forests.iter().map(|f| AdditionalCost::Exile(*f)).collect(),
            ..Payment::from_pool()
        }),
    );
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert_eq!(s.exile.len(), 5);
}

/// Marshal of Zhalfir: "Other Knights you control get +1/+1. {W}{U}, {T}: Tap
/// another target creature."
#[test]
fn marshal_of_zhalfir_pumps_other_knights_and_taps_a_creature() {
    let knight = CardDefinition::creature(
        OracleId::from_static("test-mom-m-knight"),
        "Test Knight",
        "{1}",
        &["Knight"],
        2,
        2,
    );
    let s = Scenario::new()
        .battlefield(P0, &[MARSHAL_OF_ZHALFIR, GRIZZLY_BEARS])
        .permanent(P0, knight)
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let marshal = s.find_on_battlefield(P0, &MARSHAL_OF_ZHALFIR).unwrap();
    let k = s.find_on_battlefield_named(P0, "Test Knight").unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert_eq!(s.power(k), Some(3));
    assert_eq!(s.power(marshal), Some(2), "other Knights");
    assert_eq!(s.power(bears), Some(2));
    let i = ability_index(&s, marshal, "Tap another target creature");
    assert!(
        activate(
            &s,
            P0,
            marshal,
            i,
            vec![Target::Object(marshal)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            marshal,
            i,
            vec![Target::Object(cub)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(cub).unwrap().tapped);
}

/// Rampaging Geoderm: "Trample, haste. Whenever you attack, target attacking
/// creature gets +1/+1 until end of turn. If it's attacking a battle, put a
/// +1/+1 counter on it instead."
#[test]
fn rampaging_geoderm_pumps_an_attacker_or_puts_a_counter_if_it_attacks_a_battle() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                RAMPAGING_GEODERM,
                GRIZZLY_BEARS,
                INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER,
            ],
        )
        .step(Step::DeclareAttackers)
        .build();
    let geoderm = s.find_on_battlefield(P0, &RAMPAGING_GEODERM).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let battle = s
        .find_on_battlefield(P0, &INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER)
        .unwrap();
    let s1 = attack(&s, P0, &[geoderm, bears], P1);
    let s1 = resolve_top(&choose_targets(&s1, P0, vec![Target::Object(bears)]));
    assert_eq!(s1.power(bears), Some(3));
    assert_eq!(plus_counters(&s1, bears), 0);
    let s2 = attack_at(
        &s,
        &[
            (geoderm, AttackTarget::Player(P1)),
            (bears, AttackTarget::Battle(battle)),
        ],
    );
    let s2 = resolve_top(&choose_targets(&s2, P0, vec![Target::Object(bears)]));
    assert_eq!(plus_counters(&s2, bears), 1);
    assert_eq!(s2.power(bears), Some(3));
}

/// Rankle and Torbran: "Flying, first strike, haste. Whenever Rankle and
/// Torbran deals combat damage to a player or battle, choose any number —
/// • Each player creates a Treasure token. • Each player sacrifices a
/// creature of their choice. • If a source would deal damage to a player or
/// battle this turn, it deals that much damage plus 2 instead."
#[test]
fn rankle_and_torbran_all_three_modes() {
    let s = Scenario::new()
        .battlefield(P0, &[RANKLE_AND_TORBRAN, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .card_in_hand(P0, shock())
        .build();
    let rankle = s.find_on_battlefield(P0, &RANKLE_AND_TORBRAN).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[rankle], P1);
    let s = advance_until(&s, |s| {
        s.pending.is_some() && !matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    // Choose all three modes.
    let s = match &s.pending {
        Some(Decision::TriggerMode { .. }) => {
            let s = option(&s, P0, 0);
            let s = option(&s, P0, 1);
            option(&s, P0, 2)
        }
        other => panic!("expected modes, got {other:?}"),
    };
    let s = resolve_top(&s);
    // Each player sacrifices a creature: P0 gives up the Bears (P1's only
    // creature, the Cub, goes at once).
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert_eq!(token_named(&s, P0, "Treasure Token").len(), 1);
    assert_eq!(token_named(&s, P1, "Treasure Token").len(), 1);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    let life = s.player(P1).life;
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, life - 4, "2 plus 2");
}

/// Sculpted Perfection: "When this enchantment enters, incubate 2. Phyrexians
/// you control get +1/+1."
#[test]
fn sculpted_perfection_incubates_and_pumps_phyrexians() {
    let s = Scenario::new()
        .hand(P0, &[SCULPTED_PERFECTION])
        .battlefield(P0, &[ELVISH_VATKEEPER, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let vat = s.find_on_battlefield(P0, &ELVISH_VATKEEPER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SCULPTED_PERFECTION,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let incubator = s.find_on_battlefield_named(P0, "Incubator Token").unwrap();
    assert_eq!(plus_counters(&s, incubator), 2);
    assert_eq!(s.power(vat), Some(4));
    assert_eq!(s.power(bears), Some(2));
}

/// Stormclaw Rager: "{1}, Sacrifice another creature or artifact: Put a +1/+1
/// counter on this creature and draw a card. Activate only as a sorcery."
#[test]
fn stormclaw_rager_sacrifices_another_creature_or_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[STORMCLAW_RAGER, GRIZZLY_BEARS, ORNITHOPTER])
        .library(P0, &[FOREST, MOUNTAIN])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let rager = s.find_on_battlefield(P0, &STORMCLAW_RAGER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let thopter = s.find_on_battlefield(P0, &ORNITHOPTER).unwrap();
    let i = ability_index(&s, rager, "Sacrifice another");
    let sac = |id| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    };
    assert!(
        activate(&s, P0, rager, i, vec![], sac(rager)).is_err(),
        "another"
    );
    let s = resolve_top(&activate(&s, P0, rager, i, vec![], sac(bears)).unwrap());
    assert_eq!(plus_counters(&s, rager), 1);
    assert_eq!(s.player(P0).hand.len(), 1);
    let s = resolve_top(&activate(&s, P0, rager, i, vec![], sac(thopter)).unwrap());
    assert_eq!(plus_counters(&s, rager), 2);
}

/// Thalia and The Gitrog Monster: "First strike, deathtouch. You may play an
/// additional land on each of your turns. Creatures and nonbasic lands your
/// opponents control enter tapped. Whenever Thalia and The Gitrog Monster
/// attacks, sacrifice a creature or land, then draw a card."
#[test]
fn thalia_and_the_gitrog_monster_taps_opponents_creatures_and_nonbasic_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[THALIA_AND_THE_GITROG_MONSTER])
        .active_player(P1)
        .hand(P1, &[GRIZZLY_BEARS, FOREST, OASIS])
        .mana(P1, ManaType::Green, 2)
        .build();
    let s1 = resolve_top(&cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let bears = s1.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(s1.object(bears).unwrap().tapped);
    let s2 = play_land(&s, P1, &FOREST);
    let forest = s2.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(!s2.object(forest).unwrap().tapped, "a basic land");
    let s3 = play_land(&s, P1, &OASIS);
    let oasis = s3.find_on_battlefield(P1, &OASIS).unwrap();
    assert!(s3.object(oasis).unwrap().tapped);
}

#[test]
fn thalia_and_the_gitrog_monster_allows_an_extra_land_and_sacrifices_when_attacking() {
    let s = Scenario::new()
        .battlefield(P0, &[THALIA_AND_THE_GITROG_MONSTER, FOREST])
        .hand(P0, &[MOUNTAIN, ISLAND])
        .library(P0, &[SWAMP])
        .build();
    let s = play_land(&s, P0, &MOUNTAIN);
    let s = play_land(&s, P0, &ISLAND);
    assert!(s.find_on_battlefield(P0, &ISLAND).is_some());
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let thalia = s
        .find_on_battlefield(P0, &THALIA_AND_THE_GITROG_MONSTER)
        .unwrap();
    let s = attack(&s, P0, &[thalia], P1);
    let s = resolve_top(&s);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![forest])
    } else {
        s
    };
    assert!(s.find_in_hand(P0, &SWAMP).is_some());
}

/// Yargle and Multani: an 18/6 with no abilities.
#[test]
fn yargle_and_multani_is_a_vanilla_18_6() {
    let s = Scenario::new()
        .battlefield(P0, &[YARGLE_AND_MULTANI])
        .build();
    let y = s.find_on_battlefield(P0, &YARGLE_AND_MULTANI).unwrap();
    assert_eq!((s.power(y), s.toughness(y)), (Some(18), Some(6)));
}

/// Zimone and Dina: "Whenever you draw your second card each turn, target
/// opponent loses 2 life and you gain 2 life."
#[test]
fn zimone_and_dina_drains_on_the_second_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[ZIMONE_AND_DINA])
        .card_in_hand(P0, draw_two())
        .library(P0, &[FOREST, MOUNTAIN, ISLAND])
        .build();
    let s = resolve_top(&cast(&s, P0, &DRAW_TWO, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 22);
}

const DRAW_TWO: OracleId = OracleId::from_static("test-mom-m-drawtwo");

/// A {0} instant: "Draw two cards."
fn draw_two() -> CardDefinition {
    CardDefinition::instant(DRAW_TWO, "Test Draw Two", "{0}").spell(vec![], Effect::draw(2))
}

/// Zimone and Dina: "{T}, Sacrifice another creature: Draw a card. You may
/// put a land card from your hand onto the battlefield tapped. If you control
/// eight or more lands, repeat this process once."
#[test]
fn zimone_and_dina_draws_and_may_put_a_land_and_repeats_with_eight_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[ZIMONE_AND_DINA, GRIZZLY_BEARS])
        .library(P0, &[FOREST, MOUNTAIN, ISLAND])
        .build();
    let z = s.find_on_battlefield(P0, &ZIMONE_AND_DINA).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, z, "Sacrifice another creature");
    let sac = Payment {
        additional: vec![AdditionalCost::Sacrifice(bears)],
        ..Payment::default()
    };
    let s = resolve_top(&activate(&s, P0, z, i, vec![], sac).unwrap());
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());

    // With eight lands the process repeats once.
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                ZIMONE_AND_DINA,
                GRIZZLY_BEARS,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
            ],
        )
        .library(P0, &[FOREST, MOUNTAIN, ISLAND])
        .build();
    let z = s.find_on_battlefield(P0, &ZIMONE_AND_DINA).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let sac = Payment {
        additional: vec![AdditionalCost::Sacrifice(bears)],
        ..Payment::default()
    };
    let s = resolve_top(&activate(&s, P0, z, i, vec![], sac).unwrap());
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    // Eight lands now: the second round.
    let mountain = s.find_in_hand(P0, &MOUNTAIN).unwrap();
    let s = choose(&s, P0, vec![mountain]);
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_some());
}

/// Defeats the Siege `card` (P0's) with four hasty Dragons attacking it,
/// leaving its "cast it transformed" choice pending, and returns the state.
fn defeat_siege(builder: Scenario, card: &OracleId) -> GameState {
    let s = builder
        .battlefield(P0, std::slice::from_ref(card))
        .permanent(P0, dragon())
        .permanent(P0, dragon())
        .permanent(P0, dragon())
        .permanent(P0, dragon())
        .step(Step::DeclareAttackers)
        .build();
    let b = s.find_on_battlefield(P0, card).unwrap();
    let dragons: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.oracle_id.as_ref() == Some(&DRAGON))
        .map(|o| o.id)
        .collect();
    let s = attack_at(
        &s,
        &dragons
            .iter()
            .map(|d| (*d, AttackTarget::Battle(b)))
            .collect::<Vec<_>>(),
    );
    let s = advance_until(&s, |s| !s.stack.is_empty());
    resolve_top(&s)
}

/// Invasion of Amonkhet: "When this Siege enters, each player mills three
/// cards, then each opponent discards a card and you draw a card."
#[test]
fn invasion_of_amonkhet_mills_each_player_then_drains_a_card() {
    let s = Scenario::new()
        .hand(P0, &[INVASION_OF_AMONKHET_LAZOTEP_CONVERT])
        .hand(P1, &[FOREST])
        .library(P0, &[ISLAND, MOUNTAIN, SWAMP, PLAINS, FOREST])
        .library(P1, &[ISLAND, MOUNTAIN, SWAMP, PLAINS])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INVASION_OF_AMONKHET_LAZOTEP_CONVERT,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    // 3 milled each; P1 discarded its Forest, P0 drew a fourth card.
    assert_eq!(s.player(P0).graveyard.len(), 3);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P1).graveyard.len(), 4);
    assert!(s.player(P1).hand.is_empty());
}

/// Lazotep Convert: "You may have this creature enter as a copy of any
/// creature card in a graveyard, except it's a 4/4 black Zombie in addition
/// to its other colors and types."
#[test]
fn lazotep_convert_enters_as_a_4_4_zombie_copy_of_a_graveyard_creature() {
    let s = defeat_siege(
        Scenario::new().graveyard(P1, &[SERRA_ANGEL]),
        &INVASION_OF_AMONKHET_LAZOTEP_CONVERT,
    );
    let card = exiled(&s, &INVASION_OF_AMONKHET_LAZOTEP_CONVERT);
    let s = cast_from(&s, P0, card, vec![], free()).unwrap();
    let s = resolve_top(&s);
    let Some(Decision::EnterAsCopy { candidates, .. }) = &s.pending else {
        panic!("expected the copy choice, got {:?}", s.pending);
    };
    let angel = s.find_in_graveyard(P1, &SERRA_ANGEL).unwrap();
    assert_eq!(candidates, &vec![angel]);
    let s = choose(&s, P0, vec![angel]);
    let copy = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Serra Angel")
        .map(|o| o.id)
        .expect("a copy of Serra Angel");
    assert_eq!((s.power(copy), s.toughness(copy)), (Some(4), Some(4)));
    let c = s.characteristics(copy).unwrap();
    assert!(c.has_subtype("Zombie") && c.has_subtype("Angel"));
    assert!(c.colors.contains(&Color::Black) && c.colors.contains(&Color::White));
}

/// Invasion of Azgol: "When this Siege enters, target player sacrifices a
/// creature or planeswalker of their choice and loses 1 life."
#[test]
fn invasion_of_azgol_makes_a_player_sacrifice_and_lose_life() {
    let s = Scenario::new()
        .hand(P0, &[INVASION_OF_AZGOL_ASHEN_REAPER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INVASION_OF_AZGOL_ASHEN_REAPER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.player(P1).life, 19);
}

/// Ashen Reaper: "Menace. At the beginning of your end step, put a +1/+1
/// counter on this creature if a permanent was put into a graveyard from the
/// battlefield this turn."
#[test]
fn ashen_reaper_grows_only_if_a_permanent_went_to_a_graveyard_this_turn() {
    let quiet = Scenario::new()
        .battlefield_transformed(P0, &[INVASION_OF_AZGOL_ASHEN_REAPER])
        .step(Step::PostcombatMain)
        .build();
    let reaper = quiet
        .find_on_battlefield(P0, &INVASION_OF_AZGOL_ASHEN_REAPER)
        .unwrap();
    assert!(quiet.has_keyword(reaper, Keyword::Menace));
    let quiet = through_end_step(&quiet);
    assert_eq!(plus_counters(&quiet, reaper), 0);

    let s = Scenario::new()
        .battlefield_transformed(P0, &[INVASION_OF_AZGOL_ASHEN_REAPER])
        .battlefield(P1, &[BEAR_CUB])
        .card_in_hand(P0, shock())
        .step(Step::PostcombatMain)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    let s = through_end_step(&s);
    assert_eq!(plus_counters(&s, reaper), 1);

    // Not an intervening "if": it triggers anyway and checks as it
    // resolves, so a creature dying in response counts (the ruling).
    let s = Scenario::new()
        .battlefield_transformed(P0, &[INVASION_OF_AZGOL_ASHEN_REAPER])
        .battlefield(P1, &[BEAR_CUB])
        .card_in_hand(P0, shock())
        .step(Step::PostcombatMain)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, reaper), 1);
}

/// Invasion of Ergamon: "When this Siege enters, create a Treasure token.
/// Then you may discard a card. If you do, draw a card."
#[test]
fn invasion_of_ergamon_makes_a_treasure_and_may_loot() {
    let build = || {
        Scenario::new()
            .hand(P0, &[INVASION_OF_ERGAMON_TRUGA_CLIFFCHARGER, GRIZZLY_BEARS])
            .library(P0, &[FOREST])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Green, 1)
            .build()
    };
    let s = build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INVASION_OF_ERGAMON_TRUGA_CLIFFCHARGER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield_named(P0, "Treasure Token").is_some());
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());

    let s = build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INVASION_OF_ERGAMON_TRUGA_CLIFFCHARGER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![]);
    assert!(s.find_in_hand(P0, &FOREST).is_none());
}

/// Truga Cliffcharger: "Trample. When this creature enters, you may discard a
/// card. If you do, search your library for a land or battle card, reveal it,
/// put it into your hand, then shuffle."
#[test]
fn truga_cliffcharger_discards_to_fetch_a_land_or_battle() {
    let s = defeat_siege(
        Scenario::new()
            .hand(P0, &[GRIZZLY_BEARS])
            .library(P0, &[LIGHTNING_BOLT, MOUNTAIN]),
        &INVASION_OF_ERGAMON_TRUGA_CLIFFCHARGER,
    );
    let card = exiled(&s, &INVASION_OF_ERGAMON_TRUGA_CLIFFCHARGER);
    let s = cast_from(&s, P0, card, vec![], free()).unwrap();
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    let mountain = find_in_library(&s, P0, &MOUNTAIN).unwrap();
    let bolt = find_in_library(&s, P0, &LIGHTNING_BOLT).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bolt]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "land or battle cards only"
    );
    let s = choose(&s, P0, vec![mountain]);
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some());
    let truga = s
        .find_on_battlefield(P0, &INVASION_OF_ERGAMON_TRUGA_CLIFFCHARGER)
        .unwrap();
    assert!(s.has_keyword(truga, Keyword::Trample));
}

/// Invasion of Kaladesh: "When this Siege enters, create a 1/1 colorless
/// Thopter artifact creature token with flying." Aetherwing: "Flying.
/// Aetherwing's power is equal to the number of artifacts you control. Crew
/// 1"
#[test]
fn invasion_of_kaladesh_makes_a_thopter() {
    let s = Scenario::new()
        .hand(P0, &[INVASION_OF_KALADESH_AETHERWING_GOLDEN_SCALE_FLAGSHIP])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INVASION_OF_KALADESH_AETHERWING_GOLDEN_SCALE_FLAGSHIP,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let thopter = s.find_on_battlefield_named(P0, "Thopter Token").unwrap();
    assert!(s.has_keyword(thopter, Keyword::Flying));
    assert_eq!((s.power(thopter), s.toughness(thopter)), (Some(1), Some(1)));
}

#[test]
fn aetherwing_counts_artifacts_and_crews() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[INVASION_OF_KALADESH_AETHERWING_GOLDEN_SCALE_FLAGSHIP])
        .battlefield(P0, &[ORNITHOPTER, GRIZZLY_BEARS])
        .build();
    let wing = s
        .find_on_battlefield(P0, &INVASION_OF_KALADESH_AETHERWING_GOLDEN_SCALE_FLAGSHIP)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    // Two artifacts: itself and the Ornithopter.
    assert_eq!(s.characteristics(wing).unwrap().power, Some(2));
    assert_eq!(s.characteristics(wing).unwrap().toughness, Some(4));
    let i = ability_index(&s, wing, "Crew");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            wing,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![bears])],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert!(s.characteristics(wing).unwrap().is_creature());
    assert!(s.has_keyword(wing, Keyword::Flying));
}

/// Invasion of Lorwyn: "When this Siege enters, destroy target non-Elf
/// creature an opponent controls with power X or less, where X is the number
/// of lands you control." Winnowing Forces: its P/T are the number of lands.
#[test]
fn invasion_of_lorwyn_destroys_a_small_non_elf_creature() {
    let elf = CardDefinition::creature(
        OracleId::from_static("test-mom-m-elf"),
        "Test Elf",
        "{1}",
        &["Elf"],
        1,
        1,
    );
    let s = Scenario::new()
        .hand(P0, &[INVASION_OF_LORWYN_WINNOWING_FORCES])
        .battlefield(P0, &[FOREST, FOREST])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .permanent(P1, elf)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let elf = s.find_on_battlefield_named(P1, "Test Elf").unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INVASION_OF_LORWYN_WINNOWING_FORCES,
        vec![],
        Payment::from_pool(),
    ));
    for illegal in [angel, elf] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(illegal)]
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "power 4 > 2 lands / an Elf"
        );
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

#[test]
fn winnowing_forces_is_as_big_as_your_land_count() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[INVASION_OF_LORWYN_WINNOWING_FORCES])
        .battlefield(P0, &[FOREST, FOREST, MOUNTAIN])
        .build();
    let w = s
        .find_on_battlefield(P0, &INVASION_OF_LORWYN_WINNOWING_FORCES)
        .unwrap();
    assert_eq!((s.power(w), s.toughness(w)), (Some(3), Some(3)));
}

/// Invasion of Moag: "When this Siege enters, put a +1/+1 counter on each
/// creature you control." Bloomwielder Dryads: "Ward {2}. At the beginning of
/// your end step, put a +1/+1 counter on target creature you control."
#[test]
fn invasion_of_moag_puts_a_counter_on_each_of_your_creatures() {
    let s = Scenario::new()
        .hand(P0, &[INVASION_OF_MOAG_BLOOMWIELDER_DRYADS])
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let mine = s.find_all_on_battlefield(P0, &BEAR_CUB)[0];
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INVASION_OF_MOAG_BLOOMWIELDER_DRYADS,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, mine), 1);
    assert_eq!(plus_counters(&s, bears), 1);
    assert_eq!(plus_counters(&s, theirs), 0);
}

#[test]
fn bloomwielder_dryads_has_ward_and_grows_a_creature_each_end_step() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[INVASION_OF_MOAG_BLOOMWIELDER_DRYADS])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .step(Step::PostcombatMain)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let dryads = s
        .find_on_battlefield(P0, &INVASION_OF_MOAG_BLOOMWIELDER_DRYADS)
        .unwrap();
    assert!(
        s.abilities_of(dryads)
            .iter()
            .any(|a| matches!(a, Ability::Triggered(t) if t.text.as_deref().is_some_and(|t| t.starts_with("Ward"))))
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(plus_counters(&s, bears), 1);
}

/// Invasion of New Capenna: "When this Siege enters, you may sacrifice an
/// artifact or creature. When you do, exile target artifact or creature an
/// opponent controls."
#[test]
fn invasion_of_new_capenna_sacrifices_to_exile() {
    let build = || {
        Scenario::new()
            .hand(P0, &[INVASION_OF_NEW_CAPENNA_HOLY_FRAZZLE_CANNON])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[SERRA_ANGEL])
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Black, 1)
            .build()
    };
    let s = build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INVASION_OF_NEW_CAPENNA_HOLY_FRAZZLE_CANNON,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![bears]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Serra Angel")
    );

    let s = build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INVASION_OF_NEW_CAPENNA_HOLY_FRAZZLE_CANNON,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![]);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

/// Holy Frazzle-Cannon: "Whenever equipped creature attacks, put a +1/+1
/// counter on that creature and each other creature you control that shares a
/// creature type with it. Equip {1}"
#[test]
fn holy_frazzle_cannon_grows_the_attacker_and_its_type_mates() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[INVASION_OF_NEW_CAPENNA_HOLY_FRAZZLE_CANNON])
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB, LLANOWAR_ELVES])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let cannon = s
        .find_on_battlefield(P0, &INVASION_OF_NEW_CAPENNA_HOLY_FRAZZLE_CANNON)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let i = ability_index(&s, cannon, "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            cannon,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, bears), 1);
    assert_eq!(plus_counters(&s, cub), 1, "both Bears");
    assert_eq!(plus_counters(&s, elves), 0);
}

/// Invasion of New Phyrexia: "When this Siege enters, create X 2/2 white and
/// blue Knight creature tokens with vigilance."
#[test]
fn invasion_of_new_phyrexia_creates_x_knights() {
    let s = Scenario::new()
        .hand(P0, &[INVASION_OF_NEW_PHYREXIA_TEFERI_AKOSA_OF_ZHALFIR])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &INVASION_OF_NEW_PHYREXIA_TEFERI_AKOSA_OF_ZHALFIR,
        vec![],
        3,
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let knights = token_named(&s, P0, "Knight Token");
    assert_eq!(knights.len(), 3);
    for k in knights {
        assert_eq!((s.power(k), s.toughness(k)), (Some(2), Some(2)));
        assert!(s.has_keyword(k, Keyword::Vigilance));
    }
}

/// Teferi Akosa of Zhalfir +1: "Draw two cards. Then discard two cards unless
/// you discard a creature card."
#[test]
fn teferi_akosa_plus_one_draws_two_then_discards_two_or_a_creature() {
    let build = || {
        Scenario::new()
            .battlefield_transformed(P0, &[INVASION_OF_NEW_PHYREXIA_TEFERI_AKOSA_OF_ZHALFIR])
            .hand(P0, &[GRIZZLY_BEARS])
            .library(P0, &[FOREST, MOUNTAIN, ISLAND])
            .build()
    };
    let activate_plus = |s: &GameState| {
        let teferi = s
            .find_on_battlefield(P0, &INVASION_OF_NEW_PHYREXIA_TEFERI_AKOSA_OF_ZHALFIR)
            .unwrap();
        let i = ability_index(s, teferi, "+1:");
        resolve_top(&activate(s, P0, teferi, i, vec![], Payment::default()).unwrap())
    };
    // Discarding the creature card is the whole price.
    let s = activate_plus(&build());
    assert_eq!(s.player(P0).hand.len(), 3);
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    // Otherwise two cards.
    let s = activate_plus(&build());
    let s = choose(&s, P0, vec![]);
    let hand = s.player(P0).hand.clone();
    let s = choose(&s, P0, vec![hand[0], hand[1]]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).graveyard.len(), 2);
}

/// Teferi Akosa of Zhalfir −2: "You get an emblem with 'Knights you control
/// get +1/+0 and have ward {1}.'"
#[test]
fn teferi_akosa_minus_two_makes_a_knight_emblem() {
    let knight = CardDefinition::creature(
        OracleId::from_static("test-mom-m-knight2"),
        "Test Knight",
        "{1}",
        &["Knight"],
        2,
        2,
    );
    let s = Scenario::new()
        .battlefield_transformed(P0, &[INVASION_OF_NEW_PHYREXIA_TEFERI_AKOSA_OF_ZHALFIR])
        .permanent(P0, knight)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .build();
    let teferi = s
        .find_on_battlefield(P0, &INVASION_OF_NEW_PHYREXIA_TEFERI_AKOSA_OF_ZHALFIR)
        .unwrap();
    let k = s.find_on_battlefield_named(P0, "Test Knight").unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, teferi, "−2:");
    let s = resolve_top(&activate(&s, P0, teferi, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.power(k), Some(3));
    assert_eq!(s.power(bears), Some(2));
    assert!(
        s.abilities_of(k)
            .iter()
            .any(|a| matches!(a, Ability::Triggered(t) if t.text.as_deref().is_some_and(|t| t.starts_with("Ward"))))
    );
}

/// Teferi Akosa of Zhalfir −3: "Tap any number of untapped creatures you
/// control. When you do, shuffle target nonland permanent an opponent controls
/// with mana value X or less into its owner's library, where X is the number
/// of creatures tapped this way."
#[test]
fn teferi_akosa_minus_three_taps_creatures_to_shuffle_a_permanent_away() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[INVASION_OF_NEW_PHYREXIA_TEFERI_AKOSA_OF_ZHALFIR])
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .build();
    let teferi = s
        .find_on_battlefield(P0, &INVASION_OF_NEW_PHYREXIA_TEFERI_AKOSA_OF_ZHALFIR)
        .unwrap();
    let mine: Vec<ObjectId> = s.creatures_controlled_by(P0);
    let i = ability_index(&s, teferi, "−3:");
    let s = resolve_top(&activate(&s, P0, teferi, i, vec![], Payment::default()).unwrap());
    let tapped: Vec<ObjectId> = mine
        .iter()
        .copied()
        .filter(|c| s.object(*c).unwrap().card.name != "Teferi Akosa of Zhalfir")
        .collect();
    let s = choose(&s, P0, tapped);
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(angel)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "mana value 5 is above X = 2"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(theirs)]));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.player(P1).library.len(), 1);
}

/// Invasion of Pyrulea: "When this Siege enters, scry 3, then reveal the top
/// card of your library. If it's a land or double-faced card, draw a card."
#[test]
fn invasion_of_pyrulea_draws_if_the_top_card_is_a_land_or_double_faced() {
    let build = |top: OracleId| {
        Scenario::new()
            .hand(P0, &[INVASION_OF_PYRULEA_GARGANTUAN_SLABHORN])
            .library(P0, &[top, GRIZZLY_BEARS, FOREST])
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Blue, 1)
            .build()
    };
    for (top, drew) in [
        (MOUNTAIN, true),
        (INVASION_OF_PYRULEA_GARGANTUAN_SLABHORN, true),
        (GRIZZLY_BEARS, false),
    ] {
        let s = build(top);
        let s = resolve_top(&cast(
            &s,
            P0,
            &INVASION_OF_PYRULEA_GARGANTUAN_SLABHORN,
            vec![],
            Payment::from_pool(),
        ));
        let s = resolve_top(&s);
        let s = keep_all(&s);
        assert_eq!(s.player(P0).hand.len(), usize::from(drew));
    }
}

/// Gargantuan Slabhorn: "Trample, ward {2}. Other transformed permanents you
/// control have trample and ward {2}."
#[test]
fn gargantuan_slabhorn_grants_trample_and_ward_to_other_transformed_permanents() {
    let s = Scenario::new()
        .battlefield_transformed(
            P0,
            &[
                INVASION_OF_PYRULEA_GARGANTUAN_SLABHORN,
                INVASION_OF_AZGOL_ASHEN_REAPER,
            ],
        )
        .battlefield(P0, &[GRIZZLY_BEARS])
        .build();
    let reaper = s
        .find_on_battlefield(P0, &INVASION_OF_AZGOL_ASHEN_REAPER)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let slab = s
        .find_on_battlefield(P0, &INVASION_OF_PYRULEA_GARGANTUAN_SLABHORN)
        .unwrap();
    assert!(s.has_keyword(slab, Keyword::Trample));
    assert!(s.has_keyword(reaper, Keyword::Trample));
    assert!(!s.has_keyword(bears, Keyword::Trample));
    let ward = |id: ObjectId| {
        s.abilities_of(id)
            .iter()
            .any(|a| matches!(a, Ability::Triggered(t) if t.text.as_deref().is_some_and(|t| t.starts_with("Ward"))))
    };
    assert!(ward(slab) && ward(reaper) && !ward(bears));
}

/// Invasion of Tolvada: "When this Siege enters, return target nonbattle
/// permanent card from your graveyard to the battlefield."
#[test]
fn invasion_of_tolvada_reanimates_a_nonbattle_permanent_card() {
    let s = Scenario::new()
        .hand(P0, &[INVASION_OF_TOLVADA_THE_BROKEN_SKY])
        .graveyard(
            P0,
            &[
                GRIZZLY_BEARS,
                INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER,
                LIGHTNING_BOLT,
            ],
        )
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let siege = s
        .find_in_graveyard(P0, &INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER)
        .unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INVASION_OF_TOLVADA_THE_BROKEN_SKY,
        vec![],
        Payment::from_pool(),
    ));
    for illegal in [siege, bolt] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(illegal)]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// The Broken Sky: "Creature tokens you control get +1/+0 and have lifelink.
/// At the beginning of your end step, create a 1/1 white and black Spirit
/// creature token with flying."
#[test]
fn the_broken_sky_pumps_tokens_and_makes_a_spirit_each_end_step() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[INVASION_OF_TOLVADA_THE_BROKEN_SKY])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .step(Step::PostcombatMain)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = through_end_step(&s);
    let spirit = token_named(&s, P0, "Spirit Token");
    assert_eq!(spirit.len(), 1);
    assert_eq!(s.power(spirit[0]), Some(2), "1/1 plus the +1/+0");
    assert!(s.has_keyword(spirit[0], Keyword::Lifelink));
    assert!(s.has_keyword(spirit[0], Keyword::Flying));
    assert_eq!(s.power(bears), Some(2), "not a token");
    assert!(!s.has_keyword(bears, Keyword::Lifelink));
}

/// Invasion of Xerex: "When this Siege enters, return up to one target
/// creature to its owner's hand." Vertex Paladin: "Flying. Vertex Paladin's
/// power and toughness are each equal to the number of creatures you
/// control."
#[test]
fn invasion_of_xerex_bounces_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[INVASION_OF_XEREX_VERTEX_PALADIN])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INVASION_OF_XEREX_VERTEX_PALADIN,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_some());
}

#[test]
fn vertex_paladin_is_as_big_as_your_creature_count() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[INVASION_OF_XEREX_VERTEX_PALADIN])
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let paladin = s
        .find_on_battlefield(P0, &INVASION_OF_XEREX_VERTEX_PALADIN)
        .unwrap();
    assert_eq!((s.power(paladin), s.toughness(paladin)), (Some(3), Some(3)));
    assert!(s.has_keyword(paladin, Keyword::Flying));
}
