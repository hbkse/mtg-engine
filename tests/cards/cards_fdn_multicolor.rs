//! Behaviour tests for the multicolor Foundations (FDN) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn pool() -> Payment {
    Payment::from_pool()
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// Resolves the whole stack (answering nothing).
fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

#[test]
fn ashroot_animist_attack_trigger_pumps_and_grants_trample() {
    // "Trample. Whenever this creature attacks, another target creature you
    // control gains trample and gets +X/+X until end of turn, where X is this
    // creature's power."
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ASHROOT_ANIMIST, BEAR_CUB])
        .build();
    let animist = s.find_on_battlefield(P0, &ASHROOT_ANIMIST).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(animist, Keyword::Trample));
    let s = attack(&s, P0, &[animist], P1);
    let s = choose_targets(&s, P0, vec![obj(bear)]);
    let s = resolve_top(&s);
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(6), Some(6)));
    assert!(s.has_keyword(bear, Keyword::Trample));
}

#[test]
fn ayli_eternal_pilgrim_gains_life_equal_to_sacrificed_toughness() {
    // "{1}, Sacrifice another creature: You gain life equal to the sacrificed
    // creature's toughness." The exile ability needs 10 life over starting.
    let s = Scenario::new()
        .battlefield(P0, &[AYLI_ETERNAL_PILGRIM, SERRA_ANGEL, BEAR_CUB])
        .battlefield(P1, &[AJANIS_PRIDEMATE])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let ayli = s.find_on_battlefield(P0, &AYLI_ETERNAL_PILGRIM).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let pridemate = s.find_on_battlefield(P1, &AJANIS_PRIDEMATE).unwrap();
    assert!(s.has_keyword(ayli, Keyword::Deathtouch));
    let sac = |id| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::default()
    };
    // At 20 life, the exile ability can't be activated.
    assert!(activate(&s, P0, ayli, 2, vec![obj(pridemate)], sac(bear)).is_err());
    let s = resolve_top(&activate(&s, P0, ayli, 1, vec![], sac(angel)).unwrap());
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P0).life, 24, "Serra Angel's toughness is 4");

    // At 30 life it can.
    let s = Scenario::new()
        .life(P0, 30)
        .battlefield(P0, &[AYLI_ETERNAL_PILGRIM, BEAR_CUB])
        .battlefield(P1, &[AJANIS_PRIDEMATE])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let ayli = s.find_on_battlefield(P0, &AYLI_ETERNAL_PILGRIM).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let pridemate = s.find_on_battlefield(P1, &AJANIS_PRIDEMATE).unwrap();
    let s = resolve_top(&activate(&s, P0, ayli, 2, vec![obj(pridemate)], sac(bear)).unwrap());
    assert!(s.find_on_battlefield(P1, &AJANIS_PRIDEMATE).is_none());
    assert_eq!(s.exile.len(), 1);
}

#[test]
fn balmor_battlemage_captain_pumps_team_on_instant_or_sorcery() {
    // "Flying. Whenever you cast an instant or sorcery spell, creatures you
    // control get +1/+0 and gain trample until end of turn."
    let s = Scenario::new()
        .battlefield(P0, &[BALMOR_BATTLEMAGE_CAPTAIN, BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let balmor = s
        .find_on_battlefield(P0, &BALMOR_BATTLEMAGE_CAPTAIN)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(balmor, Keyword::Flying));
    let s = cast(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P1)], pool());
    assert_eq!(s.stack.len(), 2, "the trigger is above the spell");
    let s = resolve_top(&s);
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(2)));
    assert_eq!(s.power(balmor), Some(2));
    assert!(s.has_keyword(bear, Keyword::Trample));
}

#[test]
fn cloudblazer_enters_gains_two_and_draws_two() {
    // "Flying. When this creature enters, you gain 2 life and draw two cards."
    let s = Scenario::new()
        .hand(P0, &[CLOUDBLAZER])
        .library(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &CLOUDBLAZER, vec![], pool()));
    let blazer = s.find_on_battlefield(P0, &CLOUDBLAZER).unwrap();
    assert!(s.has_keyword(blazer, Keyword::Flying));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22);
    assert_eq!(s.player(P0).hand.len(), 2);
}

#[test]
fn consuming_aberration_counts_opponents_graveyards_and_mills_to_a_land() {
    // "power and toughness are each equal to the number of cards in your
    // opponents' graveyards. Whenever you cast a spell, each opponent reveals
    // cards from the top of their library until they reveal a land card, then
    // puts those cards into their graveyard."
    let s = Scenario::new()
        .battlefield(P0, &[CONSUMING_ABERRATION])
        .graveyard(P1, &[BEAR_CUB])
        .graveyard(P0, &[BEAR_CUB, BEAR_CUB])
        .library(P1, &[OPT, BEAR_CUB, FOREST, SAVANNAH_LIONS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let ab = s.find_on_battlefield(P0, &CONSUMING_ABERRATION).unwrap();
    assert_eq!((s.power(ab), s.toughness(ab)), (Some(1), Some(1)));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        pool(),
    ));
    assert_eq!(
        s.player(P1).graveyard.len(),
        4,
        "Bear, Opt, Bear Cub, Forest"
    );
    assert_eq!(s.player(P1).library.len(), 1);
    assert_eq!((s.power(ab), s.toughness(ab)), (Some(4), Some(4)));
}

#[test]
fn deadly_brew_each_player_sacrifices_and_you_may_regrow() {
    // "Each player sacrifices a creature or planeswalker of their choice. If
    // you sacrificed a permanent this way, you may return another permanent
    // card from your graveyard to your hand."
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .graveyard(P0, &[SERRA_ANGEL, LIGHTNING_BOLT])
        .hand(P0, &[DEADLY_BREW])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &DEADLY_BREW, vec![], pool()));
    let s = resolve_all(&s);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!(
            "expected a graveyard choice, got {:?}\n{:#?}",
            s.pending, s.log
        );
    };
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    assert!(candidates.contains(&angel));
    assert!(!candidates.contains(&bear), "not the sacrificed creature");
    assert_eq!(candidates.len(), 1, "Lightning Bolt isn't a permanent card");
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
}

/// An ad-hoc instant: "You gain 3 life."
fn gain_three() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-gain-three"), "Test Gain", "{W}")
        .spell(vec![], Effect::gain_life(3))
}

fn cast_gain_three(s: &GameState) -> GameState {
    let card = s.find_in_hand_named(P0, "Test Gain").unwrap();
    cast_from(s, P0, card, vec![], pool()).unwrap()
}

#[test]
fn dreadwing_scavenger_loots_on_enter_and_attack_and_has_threshold() {
    // "Flying. Whenever this creature enters or attacks, draw a card, then
    // discard a card. Threshold — This creature gets +1/+1 and has deathtouch
    // as long as there are seven or more cards in your graveyard."
    let s = Scenario::new()
        .hand(P0, &[DREADWING_SCAVENGER])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &DREADWING_SCAVENGER, vec![], pool()));
    let s = resolve_top(&s);
    assert!(
        s.player(P0).hand.is_empty(),
        "drew the Forest, then discarded it"
    );
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    let dw = s.find_on_battlefield(P0, &DREADWING_SCAVENGER).unwrap();
    assert!(s.has_keyword(dw, Keyword::Flying));
    assert_eq!(s.power(dw), Some(2));
    assert!(!s.has_keyword(dw, Keyword::Deathtouch));

    // With six cards in the graveyard, attacking loots the seventh in.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DREADWING_SCAVENGER])
        .graveyard(P0, &[FOREST; 6])
        .hand(P0, &[OPT])
        .library(P0, &[FOREST])
        .build();
    let dw = s.find_on_battlefield(P0, &DREADWING_SCAVENGER).unwrap();
    assert_eq!(s.power(dw), Some(2));
    let s = resolve_top(&attack(&s, P0, &[dw], P1));
    let opt = s.find_in_hand(P0, &OPT).unwrap();
    assert_eq!(s.player(P0).hand.len(), 2);
    let s = choose(&s, P0, vec![opt]);
    assert_eq!(s.player(P0).graveyard.len(), 7);
    assert_eq!((s.power(dw), s.toughness(dw)), (Some(3), Some(3)));
    assert!(s.has_keyword(dw, Keyword::Deathtouch));
}

#[test]
fn drogskol_reaver_draws_whenever_you_gain_life() {
    // "Flying. Double strike. Lifelink. Whenever you gain life, draw a card."
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DROGSKOL_REAVER])
        .library(P0, &[FOREST, FOREST, FOREST])
        .build();
    let reaver = s.find_on_battlefield(P0, &DROGSKOL_REAVER).unwrap();
    assert!(s.has_keyword(reaver, Keyword::Flying));
    let s = attack(&s, P0, &[reaver], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::EndOfCombat && s.stack.is_empty()
    });
    assert_eq!(s.player(P1).life, 14, "double strike: 3 + 3");
    assert_eq!(s.player(P0).life, 26, "lifelink twice");
    assert_eq!(s.player(P0).hand.len(), 2, "one draw per life gain");
}

#[test]
fn elenda_saint_of_dusk_grows_with_life_and_has_hexproof_from_instants() {
    // "Lifelink, hexproof from instants. As long as your life total is greater
    // than your starting life total, Elenda gets +1/+1 and has menace. Elenda
    // gets an additional +5/+5 as long as your life total is at least 10
    // greater than your starting life total."
    let at = |life| {
        let s = Scenario::new()
            .life(P0, life)
            .battlefield(P0, &[ELENDA_SAINT_OF_DUSK])
            .build();
        let e = s.find_on_battlefield(P0, &ELENDA_SAINT_OF_DUSK).unwrap();
        assert!(s.has_keyword(e, Keyword::Lifelink));
        (
            s.power(e).unwrap(),
            s.toughness(e).unwrap(),
            s.has_keyword(e, Keyword::Menace),
        )
    };
    assert_eq!(at(20), (4, 4, false));
    assert_eq!(at(21), (5, 5, true));
    assert_eq!(at(29), (5, 5, true));
    assert_eq!(at(30), (10, 10, true));

    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ELENDA_SAINT_OF_DUSK])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let e = s.find_on_battlefield(P0, &ELENDA_SAINT_OF_DUSK).unwrap();
    assert!(
        try_cast(&s, P1, &LIGHTNING_BOLT, vec![obj(e)], pool()).is_err(),
        "hexproof from instants"
    );
}

#[test]
fn empyrean_eagle_pumps_other_flyers() {
    // "Flying. Other creatures you control with flying get +1/+1."
    let s = Scenario::new()
        .battlefield(P0, &[EMPYREAN_EAGLE, SERRA_ANGEL, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let eagle = s.find_on_battlefield(P0, &EMPYREAN_EAGLE).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let their_angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(s.has_keyword(eagle, Keyword::Flying));
    assert_eq!((s.power(eagle), s.toughness(eagle)), (Some(2), Some(3)));
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(5), Some(5)));
    assert_eq!(s.power(bear), Some(2));
    assert_eq!(s.power(their_angel), Some(4));
}

#[test]
fn enigma_drake_power_counts_instants_and_sorceries_in_graveyard() {
    // "Flying. Enigma Drake's power is equal to the number of instant and
    // sorcery cards in your graveyard."
    let s = Scenario::new()
        .battlefield(P0, &[ENIGMA_DRAKE])
        .graveyard(P0, &[LIGHTNING_BOLT, DEADLY_BREW, BEAR_CUB])
        .graveyard(P1, &[OPT])
        .hand(P0, &[OPT])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let drake = s.find_on_battlefield(P0, &ENIGMA_DRAKE).unwrap();
    assert!(s.has_keyword(drake, Keyword::Flying));
    assert_eq!((s.power(drake), s.toughness(drake)), (Some(2), Some(4)));
    let s = resolve_all(&cast(&s, P0, &OPT, vec![], pool()));
    let s = match s.pending {
        Some(_) => resolve_all(&choose(&s, P0, vec![])),
        None => s,
    };
    assert_eq!(s.power(drake), Some(3), "Opt joined the graveyard");
}

#[test]
fn fiendish_panda_grows_on_life_gain_and_reanimates_on_death() {
    // "Whenever you gain life, put a +1/+1 counter on this creature. When this
    // creature dies, return another target non-Bear creature card with mana
    // value less than or equal to this creature's power from your graveyard to
    // the battlefield."
    let s = Scenario::new()
        .battlefield(P0, &[FIENDISH_PANDA])
        .card_in_hand(P0, gain_three())
        .mana(P0, ManaType::White, 1)
        .build();
    let panda = s.find_on_battlefield(P0, &FIENDISH_PANDA).unwrap();
    let s = resolve_all(&cast_gain_three(&s));
    assert_eq!(s.player(P0).life, 23);
    assert_eq!((s.power(panda), s.toughness(panda)), (Some(4), Some(3)));

    let s = Scenario::new()
        .battlefield(P0, &[FIENDISH_PANDA])
        .counters(P0, &FIENDISH_PANDA, CounterKind::PlusOnePlusOne, 1)
        .graveyard(P0, &[SAVANNAH_LIONS, BEAR_CUB, SERRA_ANGEL])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let panda = s.find_on_battlefield(P0, &FIENDISH_PANDA).unwrap();
    let s = resolve_top(&cast(&s, P0, &LIGHTNING_BOLT, vec![obj(panda)], pool()));
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { .. })),
        "{:?}",
        s.pending
    );
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let pick = |t| {
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(t)],
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(pick(bear).is_err(), "Bear Cub is a Bear");
    assert!(pick(angel).is_err(), "mana value 5 is more than power 4");
    let s = resolve_top(&pick(lions).unwrap());
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
}

#[test]
fn garna_bloodfist_of_keld_draws_for_attackers_and_pings_otherwise() {
    // "Whenever another creature you control dies, draw a card if it was
    // attacking. Otherwise, Garna deals 1 damage to each opponent."
    let s = Scenario::new()
        .battlefield(P0, &[GARNA_BLOODFIST_OF_KELD, BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_all(&cast(&s, P0, &LIGHTNING_BOLT, vec![obj(bear)], pool()));
    assert_eq!(s.player(P1).life, 19);
    assert!(s.player(P0).hand.is_empty());

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GARNA_BLOODFIST_OF_KELD, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .library(P0, &[FOREST])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = attack(&s, P0, &[bear], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, angel, bear);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::EndOfCombat && s.stack.is_empty()
    });
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).hand.len(), 1, "it was attacking: draw");
    assert_eq!(s.player(P1).life, 20);
}

#[test]
fn halana_and_alena_put_counters_and_haste_at_beginning_of_combat() {
    // "Reach, first strike. At the beginning of combat on your turn, put X
    // +1/+1 counters on another target creature you control, where X is
    // Halana and Alena's power. That creature gains haste until end of turn."
    let s = Scenario::new()
        .battlefield(P0, &[HALANA_AND_ALENA_PARTNERS, BEAR_CUB])
        .build();
    let ha = s
        .find_on_battlefield(P0, &HALANA_AND_ALENA_PARTNERS)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(ha, Keyword::Reach) && s.has_keyword(ha, Keyword::FirstStrike));
    let s = advance_until(&s, |s| s.pending.is_some() || !s.stack.is_empty());
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bear)]));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));
    assert!(s.has_keyword(bear, Keyword::Haste));
}

fn tokens_named(s: &GameState, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.card.name == name)
        .map(|o| o.id)
        .collect()
}

#[test]
fn heroic_reinforcements_makes_soldiers_and_pumps_the_team() {
    // "Create two 1/1 white Soldier creature tokens. Until end of turn,
    // creatures you control get +1/+1 and gain haste."
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[HEROIC_REINFORCEMENTS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(&s, P0, &HEROIC_REINFORCEMENTS, vec![], pool()));
    let soldiers = tokens_named(&s, "Soldier Token");
    assert_eq!(soldiers.len(), 2);
    for id in soldiers {
        assert_eq!(s.object(id).unwrap().controller, P0);
        assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(2)));
        assert!(s.has_keyword(id, Keyword::Haste));
    }
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
    assert!(s.has_keyword(bear, Keyword::Haste));
    assert_eq!(
        (s.power(lions), s.toughness(lions)),
        (Some(2), Some(1)),
        "only your creatures"
    );
    assert!(!s.has_keyword(lions, Keyword::Haste));
}

#[test]
fn kykar_zephyr_awakener_makes_a_spirit_or_blinks_a_creature() {
    // "Flying. Whenever you cast a noncreature spell, choose one — Exile
    // another target creature you control. Return that card to the
    // battlefield under its owner's control at the beginning of the next end
    // step; or create a 1/1 white Spirit creature token with flying."
    let s = Scenario::new()
        .battlefield(P0, &[KYKAR_ZEPHYR_AWAKENER, BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P1)], pool());
    assert!(matches!(s.pending, Some(Decision::TriggerMode { .. })));

    let spirit = resolve_top(&option(&s, P0, 1));
    let spirits = tokens_named(&spirit, "Spirit Token");
    assert_eq!(spirits.len(), 1);
    assert!(spirit.has_keyword(spirits[0], Keyword::Flying));
    assert_eq!(spirit.power(spirits[0]), Some(1));

    let s = resolve_top(&choose_targets(&option(&s, P0, 0), P0, vec![obj(bear)]));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert_eq!(s.exile.len(), 1);
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.stack.is_empty());
    assert!(
        s.find_on_battlefield(P0, &BEAR_CUB).is_some(),
        "returned at the beginning of the end step"
    );
}

#[test]
fn mortify_destroys_a_creature_or_an_enchantment() {
    // "Destroy target creature or enchantment."
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL, ANTHEM_OF_CHAMPIONS, FOREST])
        .hand(P0, &[MORTIFY])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let anthem = s.find_on_battlefield(P1, &ANTHEM_OF_CHAMPIONS).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(try_cast(&s, P0, &MORTIFY, vec![obj(forest)], pool()).is_err());
    let a = resolve_top(&cast(&s, P0, &MORTIFY, vec![obj(angel)], pool()));
    assert!(a.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    let e = resolve_top(&cast(&s, P0, &MORTIFY, vec![obj(anthem)], pool()));
    assert!(e.find_in_graveyard(P1, &ANTHEM_OF_CHAMPIONS).is_some());
}

#[test]
fn ovika_makes_goblins_equal_to_the_spells_mana_value_with_haste_this_turn() {
    // "Flying. Ward—{3}, Pay 3 life. Whenever you cast a noncreature spell,
    // create X 1/1 red Phyrexian Goblin creature tokens, where X is the mana
    // value of that spell. They gain haste until end of turn."
    let s = Scenario::new()
        .battlefield(P0, &[OVIKA_ENIGMA_GOLIATH, BEAR_CUB])
        .hand(P0, &[UNFLINCHING_COURAGE])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let ovika = s.find_on_battlefield(P0, &OVIKA_ENIGMA_GOLIATH).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(ovika, Keyword::Flying));
    let s = resolve_top(&cast(&s, P0, &UNFLINCHING_COURAGE, vec![obj(bear)], pool()));
    let goblins = tokens_named(&s, "Phyrexian Goblin Token");
    assert_eq!(goblins.len(), 3, "Unflinching Courage has mana value 3");
    assert!(goblins.iter().all(|g| s.has_keyword(*g, Keyword::Haste)
        && s.power(*g) == Some(1)
        && s.object(*g).unwrap().controller == P0));
    // "Until end of turn": on the next turn they no longer have haste.
    let s = advance_until(&s, |s| s.turn.number == 2);
    let goblins = tokens_named(&s, "Phyrexian Goblin Token");
    assert!(!goblins.is_empty());
    assert!(goblins.iter().all(|g| !s.has_keyword(*g, Keyword::Haste)));
}

#[test]
fn perforating_artist_raid_opponent_sacrifices_discards_or_loses_three() {
    // "Deathtouch. Raid — At the beginning of your end step, if you attacked
    // this turn, each opponent loses 3 life unless that player sacrifices a
    // nonland permanent of their choice or discards a card."
    let base = || {
        Scenario::new()
            .step(Step::PostcombatMain)
            .attacked_this_turn(true)
            .battlefield(P0, &[PERFORATING_ARTIST])
    };
    let at_trigger = |s: &GameState| {
        advance_until(s, |s| {
            s.pending.is_some() || (s.turn.step == Step::End && !s.stack.is_empty())
        })
    };
    // Nothing to sacrifice or discard: loses 3.
    let s = at_trigger(&base().battlefield(P1, &[FOREST]).build());
    let artist = s.find_on_battlefield(P0, &PERFORATING_ARTIST).unwrap();
    assert!(s.has_keyword(artist, Keyword::Deathtouch));
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);

    // A creature to sacrifice.
    let s = at_trigger(&base().battlefield(P1, &[BEAR_CUB]).hand(P1, &[OPT]).build());
    let s = resolve_top(&s);
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let sacrificed = choose(&s, P1, vec![bear]);
    assert!(sacrificed.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!(sacrificed.player(P1).life, 20);
    assert!(sacrificed.pending.is_none());
    // Declining the sacrifice, then discarding.
    let declined = choose(&s, P1, vec![]);
    let opt = declined.find_in_hand(P1, &OPT).unwrap();
    let discarded = choose(&declined, P1, vec![opt]);
    assert!(discarded.find_in_graveyard(P1, &OPT).is_some());
    assert_eq!(discarded.player(P1).life, 20);
    // Declining both.
    let lost = choose(&declined, P1, vec![]);
    assert_eq!(lost.player(P1).life, 17);

    // No attack this turn: no trigger.
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield(P0, &[PERFORATING_ARTIST])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Cleanup || s.turn.number == 2);
    assert_eq!(s.player(P1).life, 20);
}

#[test]
fn prime_speaker_zegana_enters_with_counters_and_draws_its_power() {
    // "Prime Speaker Zegana enters with X +1/+1 counters on it, where X is the
    // greatest power among other creatures you control. When Prime Speaker
    // Zegana enters, draw cards equal to its power."
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL, BEAR_CUB])
        .battlefield(P1, &[OVIKA_ENIGMA_GOLIATH])
        .hand(P0, &[PRIME_SPEAKER_ZEGANA])
        .library(P0, &[FOREST; 7])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &PRIME_SPEAKER_ZEGANA, vec![], pool()));
    let z = s.find_on_battlefield(P0, &PRIME_SPEAKER_ZEGANA).unwrap();
    assert_eq!((s.power(z), s.toughness(z)), (Some(5), Some(5)));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 5);
}

#[test]
fn ruby_daring_tracker_pumps_with_a_big_friend_and_taps_for_r_or_g() {
    // "Haste. Whenever Ruby attacks while you control a creature with power 4
    // or greater, Ruby gets +2/+2 until end of turn. {T}: Add {R} or {G}."
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RUBY_DARING_TRACKER, SERRA_ANGEL])
        .build();
    let ruby = s.find_on_battlefield(P0, &RUBY_DARING_TRACKER).unwrap();
    assert!(s.has_keyword(ruby, Keyword::Haste));
    let s = resolve_top(&attack(&s, P0, &[ruby], P1));
    assert_eq!((s.power(ruby), s.toughness(ruby)), (Some(3), Some(4)));

    // Ruling (rule 603.2): the big creature leaving before the ability
    // resolves doesn't matter.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RUBY_DARING_TRACKER, SERRA_ANGEL, ISLAND])
        .hand(P0, &[UNSUMMON])
        .build();
    let ruby = s.find_on_battlefield(P0, &RUBY_DARING_TRACKER).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let s = attack(&s, P0, &[ruby], P1);
    let s = cast(
        &s,
        P0,
        &UNSUMMON,
        vec![Target::Object(angel)],
        Payment::tap(&[island]),
    );
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.power(ruby), Some(3));

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RUBY_DARING_TRACKER, BEAR_CUB])
        .build();
    let ruby = s.find_on_battlefield(P0, &RUBY_DARING_TRACKER).unwrap();
    let s = attack(&s, P0, &[ruby], P1);
    assert!(s.stack.is_empty(), "no creature with power 4 or greater");
    assert_eq!(s.power(ruby), Some(1));

    let s = Scenario::new()
        .battlefield(P0, &[RUBY_DARING_TRACKER])
        .build();
    let ruby = s.find_on_battlefield(P0, &RUBY_DARING_TRACKER).unwrap();
    let ability = s.object(ruby).unwrap().card.abilities.len() - 1;
    for mana in [ManaType::Red, ManaType::Green] {
        let t = activate_for_mana(&s, P0, ruby, ability, pool(), mana).unwrap();
        assert_eq!(t.player(P0).mana_pool.get(mana), 1);
        assert!(t.object(ruby).unwrap().tapped);
    }
    assert!(activate_for_mana(&s, P0, ruby, ability, pool(), ManaType::Blue).is_err());
}

#[test]
fn swiftblade_vindicator_double_strikes_without_tapping() {
    // "Double strike, vigilance, trample."
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SWIFTBLADE_VINDICATOR])
        .build();
    let sv = s.find_on_battlefield(P0, &SWIFTBLADE_VINDICATOR).unwrap();
    assert!(s.has_keyword(sv, Keyword::Trample));
    let s = attack(&s, P0, &[sv], P1);
    assert!(!s.object(sv).unwrap().tapped, "vigilance");
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 18, "double strike");
}

#[test]
fn tatyova_benthic_druid_landfall_gains_and_draws() {
    // "Landfall — Whenever a land you control enters, you gain 1 life and draw
    // a card."
    let s = Scenario::new()
        .battlefield(P0, &[TATYOVA_BENTHIC_DRUID])
        .hand(P0, &[FOREST])
        .library(P0, &[OPT])
        .build();
    let s = resolve_top(&play_land(&s, P0, &FOREST));
    assert_eq!(s.player(P0).life, 21);
    assert!(s.find_in_hand(P0, &OPT).is_some());
}

#[test]
fn trygon_predator_may_destroy_an_artifact_or_enchantment_of_the_damaged_player() {
    // "Flying. Whenever this creature deals combat damage to a player, you may
    // destroy target artifact or enchantment that player controls."
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[TRYGON_PREDATOR, ANTHEM_OF_CHAMPIONS])
        .battlefield(P1, &[ANTHEM_OF_CHAMPIONS])
        .build();
    let trygon = s.find_on_battlefield(P0, &TRYGON_PREDATOR).unwrap();
    let mine = s.find_on_battlefield(P0, &ANTHEM_OF_CHAMPIONS).unwrap();
    let theirs = s.find_on_battlefield(P1, &ANTHEM_OF_CHAMPIONS).unwrap();
    assert!(s.has_keyword(trygon, Keyword::Flying));
    let s = attack(&s, P0, &[trygon], P1);
    let s = advance_until(&s, |s| {
        s.pending.is_some() && s.turn.step == Step::CombatDamage
    });
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let own = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![obj(mine)],
        },
        &ApplyFlags::NONE,
    );
    assert!(own.is_err(), "only what the damaged player controls");
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(theirs)]));
    let declined = option(&s, P0, 0);
    assert!(
        declined
            .find_on_battlefield(P1, &ANTHEM_OF_CHAMPIONS)
            .is_some()
    );
    let destroyed = option(&s, P0, 1);
    assert!(
        destroyed
            .find_in_graveyard(P1, &ANTHEM_OF_CHAMPIONS)
            .is_some()
    );
}

#[test]
fn unflinching_courage_gives_plus_two_trample_and_lifelink() {
    // "Enchant creature. Enchanted creature gets +2/+2 and has trample and
    // lifelink."
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[UNFLINCHING_COURAGE])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &UNFLINCHING_COURAGE, vec![obj(bear)], pool()));
    assert!(s.find_on_battlefield(P0, &UNFLINCHING_COURAGE).is_some());
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));
    assert!(s.has_keyword(bear, Keyword::Trample) && s.has_keyword(bear, Keyword::Lifelink));
}

#[test]
fn wardens_of_the_cycle_morbid_end_step_modes() {
    // "Morbid — At the beginning of your end step, if a creature died this
    // turn, choose one — You gain 2 life; or you draw a card and you lose 1
    // life."
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .creature_died_this_turn(true)
        .battlefield(P0, &[WARDENS_OF_THE_CYCLE])
        .library(P0, &[FOREST])
        .build();
    let s = advance_until(&s, |s| s.pending.is_some());
    assert!(matches!(s.pending, Some(Decision::TriggerMode { .. })));
    let gained = resolve_top(&option(&s, P0, 0));
    assert_eq!(gained.player(P0).life, 22);
    let drew = resolve_top(&option(&s, P0, 1));
    assert_eq!(drew.player(P0).life, 19);
    assert_eq!(drew.player(P0).hand.len(), 1);

    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield(P0, &[WARDENS_OF_THE_CYCLE])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(
        s.pending.is_none() && s.stack.is_empty(),
        "no creature died"
    );
}

#[test]
fn zimone_paradox_sculptor_adds_counters_then_doubles_them() {
    // "At the beginning of combat on your turn, put a +1/+1 counter on each of
    // up to two target creatures you control. {G}{U}, {T}: Double the number
    // of each kind of counter on up to two target creatures and/or artifacts
    // you control."
    let s = Scenario::new()
        .battlefield(P0, &[ZIMONE_PARADOX_SCULPTOR, BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = advance_until(&s, |s| s.pending.is_some());
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bear), obj(lions)]));
    assert_eq!(s.power(bear), Some(3));
    assert_eq!((s.power(lions), s.toughness(lions)), (Some(3), Some(2)));

    let s = Scenario::new()
        .battlefield(P0, &[ZIMONE_PARADOX_SCULPTOR, BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 3)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let zimone = s.find_on_battlefield(P0, &ZIMONE_PARADOX_SCULPTOR).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&activate(&s, P0, zimone, 1, vec![obj(bear)], pool()).unwrap());
    assert_eq!(s.power(bear), Some(8), "3 counters doubled to 6");
    assert!(s.object(zimone).unwrap().tapped);
}

#[test]
fn lathril_gains_ten_life_even_when_the_opponent_cant_lose_life() {
    // "{T}, Tap ten untapped Elves you control: Each opponent loses 10 life
    // and you gain 10 life." The gain doesn't depend on the loss.
    let elf = cards::token(&cards::token_ids::ELF_WARRIOR_1_1_GREEN).unwrap();
    let mut sc = Scenario::new()
        .battlefield(P0, &[LATHRIL_BLADE_OF_THE_ELVES])
        .battlefield(P1, &[PLATINUM_EMPERION]);
    for _ in 0..10 {
        sc = sc.permanent(P0, elf.clone());
    }
    let s = sc.build();
    let lathril = s
        .find_on_battlefield(P0, &LATHRIL_BLADE_OF_THE_ELVES)
        .unwrap();
    let elves: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Elf Warrior Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(elves.len(), 10);
    let index = ability_index(&s, lathril, "Each opponent loses 10 life");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            lathril,
            index,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(elves)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 20, "Platinum Emperion: can't lose life");
    assert_eq!(s.player(P0).life, 30);
}

/// Thousand-Year Storm: "copy it for each other instant and sorcery spell
/// you've cast before it this turn": a creature spell doesn't count, and an
/// instant cast in response to a trigger doesn't count for that trigger
/// (rule 601.2i: only those cast before it).
#[test]
fn thousand_year_storm_copies_for_each_instant_or_sorcery_cast_before() {
    let gain = |name: &str| {
        CardDefinition::instant(OracleId::new(name), name, "{0}")
            .spell(vec![], Effect::gain_life(1))
    };
    let bear = CardDefinition::creature(OracleId::new("test-bear"), "Bear", "{0}", &["Bear"], 2, 2);
    let s = Scenario::new()
        .battlefield(P0, &[THOUSAND_YEAR_STORM])
        .card_in_hand(P0, bear)
        .card_in_hand(P0, gain("First"))
        .card_in_hand(P0, gain("Second"))
        .card_in_hand(P0, gain("Third"))
        .build();
    let cast_named = |s: &GameState, name: &str| {
        let card = s.find_in_hand_named(P0, name).unwrap();
        cast_from(s, P0, card, vec![], Payment::default()).unwrap()
    };
    let s = resolve_all(&cast_named(&s, "Bear"));
    let s = cast_named(&s, "First");
    let s = resolve_all(&cast_named(&s, "Second"));
    assert_eq!(s.player(P0).life, 23, "First once, Second and one copy");
    let s = resolve_all(&cast_named(&s, "Third"));
    assert_eq!(s.player(P0).life, 26, "Third and two copies");
}
