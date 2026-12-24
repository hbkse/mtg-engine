//! Behaviour tests for the multicolored Guildpact (GPT) cards: each test
//! casts, activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// P1 casts Shock at P0's Grizzly Bears and passes; P0 sacrifices Goblin
/// Flectomancer targeting the Shock, and the ability resolves.
fn flecto_on_shock(sc: Scenario) -> GameState {
    let s = sc
        .active_player(P1)
        .battlefield(P0, &[GOBLIN_FLECTOMANCER, GRIZZLY_BEARS])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let flecto = s.find_on_battlefield(P0, &GOBLIN_FLECTOMANCER).unwrap();
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let shock = s.stack[0].source_object();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    resolve_top(
        &activate(
            &s,
            P0,
            flecto,
            0,
            vec![Target::Object(shock)],
            Payment::default(),
        )
        .unwrap(),
    )
}

/// Goblin Flectomancer: "Sacrifice this creature: You may change the
/// targets of target instant or sorcery spell."
#[test]
fn goblin_flectomancer_changes_the_targets_of_a_spell() {
    let s = flecto_on_shock(Scenario::new().battlefield(P1, &[HILL_GIANT]));
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = option(&s, P0, 1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert_eq!(s.object(giant).unwrap().damage, 2);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &GOBLIN_FLECTOMANCER).is_some());
}

/// Goblin Flectomancer: changing them is optional.
#[test]
fn goblin_flectomancer_may_leave_the_targets() {
    let s = flecto_on_shock(Scenario::new().battlefield(P1, &[HILL_GIANT]));
    let s = resolve_top(&option(&s, P0, 0));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Goblin Flectomancer ruling: "If changing one of the targets would be
/// impossible, then you can't change any of the others": with no other
/// creature to murder, nothing changes.
#[test]
fn goblin_flectomancer_cant_change_without_another_legal_target() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GOBLIN_FLECTOMANCER, GRIZZLY_BEARS])
        .hand(P1, &[MURDER])
        .mana(P1, ManaType::Black, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let flecto = s.find_on_battlefield(P0, &GOBLIN_FLECTOMANCER).unwrap();
    let s = cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let murder = s.stack[0].source_object();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            flecto,
            0,
            vec![Target::Object(murder)],
            Payment::default(),
        )
        .unwrap(),
    );
    let s = option(&s, P0, 1);
    assert!(s.pending.is_none());
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Goblin Flectomancer ruling: "The ability can target any instant or
/// sorcery spell, even if it has no targets."
#[test]
fn goblin_flectomancer_can_target_a_spell_with_no_targets() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GOBLIN_FLECTOMANCER])
        .hand(P1, &[DIVINATION])
        .mana(P1, ManaType::Blue, 3)
        .library(P1, &[FOREST, FOREST])
        .build();
    let flecto = s.find_on_battlefield(P0, &GOBLIN_FLECTOMANCER).unwrap();
    let s = cast(&s, P1, &DIVINATION, vec![], Payment::from_pool());
    let spell = s.stack[0].source_object();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let s = activate(
        &s,
        P0,
        flecto,
        0,
        vec![Target::Object(spell)],
        Payment::default(),
    );
    assert!(s.is_ok());
}

/// P0 resolves Conjurer's Ban naming `named`; P0 holds a Plains and a
/// Forest, P1 Lightning Bolt and Shock with the mana for one.
fn conjurers_ban(named: &str) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[CONJURERS_BAN, PLAINS, FOREST])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .hand(P1, &[LIGHTNING_BOLT, SHOCK])
        .mana(P1, ManaType::Red, 1)
        .library(P0, &[ISLAND])
        .build();
    let s = resolve_top(&cast(&s, P0, &CONJURERS_BAN, vec![], Payment::from_pool()));
    name(&s, P0, named)
}

/// Conjurer's Ban: "spells with the chosen name can't be cast ... Draw a
/// card."
#[test]
fn conjurers_ban_stops_spells_with_the_chosen_name() {
    let s = conjurers_ban("Lightning Bolt");
    assert!(s.find_in_hand(P0, &ISLAND).is_some(), "drew a card");
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let cast_at =
        |c: &OracleId| try_cast(&s, P1, c, vec![Target::Player(P0)], Payment::from_pool()).is_ok();
    assert!(!cast_at(&LIGHTNING_BOLT));
    assert!(cast_at(&SHOCK));
}

/// Conjurer's Ban ruling: "You may name a land card to prevent it from
/// being played."
#[test]
fn conjurers_ban_naming_a_land_stops_it_being_played() {
    let s = conjurers_ban("Plains");
    let plains = s.find_in_hand(P0, &PLAINS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, plains).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = play_land(&s, P0, &FOREST);
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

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

/// Runs to the upkeep of turn `n` with its triggers on the stack.
fn to_upkeep(s: &GameState, n: u32) -> GameState {
    advance_until(s, |s| {
        s.turn.number == n && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    })
}

fn tokens(s: &GameState, p: PlayerId) -> Vec<ObjectId> {
    s.battlefield
        .iter()
        .copied()
        .filter(|id| {
            let o = s.object(*id).unwrap();
            o.card.is_token && o.controller == p
        })
        .collect()
}

/// Agent of Masks: "At the beginning of your upkeep, each opponent loses 1
/// life. You gain life equal to the life lost this way."
#[test]
fn agent_of_masks_drains_each_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[AGENT_OF_MASKS])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = settle(&to_upkeep(&s, 3));
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);
}

/// Angel of Despair: "Flying. When this creature enters, destroy target
/// permanent."
#[test]
fn angel_of_despair_destroys_a_permanent() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL, PLAINS])
        .hand(P0, &[ANGEL_OF_DESPAIR])
        .mana(P0, ManaType::White, 5)
        .mana(P0, ManaType::Black, 2)
        .build();
    let plains = bf(&s, P1, &PLAINS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ANGEL_OF_DESPAIR,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(plains)]);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &PLAINS).is_none());
    assert!(s.has_keyword(bf(&s, P0, &ANGEL_OF_DESPAIR), Keyword::Flying));
}

/// Blind Hunter: "When this creature enters or the creature it haunts dies,
/// target player loses 2 life and you gain 2 life."
#[test]
fn blind_hunter_drains_two() {
    let s = Scenario::new()
        .hand(P0, &[BLIND_HUNTER])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &BLIND_HUNTER, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 22);
    assert!(s.has_keyword(bf(&s, P0, &BLIND_HUNTER), Keyword::Flying));
}

/// Borborygmos: "Trample. Whenever Borborygmos deals combat damage to a
/// player, put a +1/+1 counter on each creature you control."
#[test]
fn borborygmos_pumps_every_creature_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[BORBORYGMOS, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let b = bf(&s, P0, &BORBORYGMOS);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    let s = hit_unblocked(&s, b);
    let s = settle(&s);
    assert_eq!(s.power(b), Some(7));
    assert_eq!(s.power(bears), Some(3));
    assert_eq!(s.power(theirs), Some(2));
}

/// Burning-Tree Bloodscale: "{2}{R}: Target creature can't block this
/// creature this turn. {2}{G}: Target creature blocks this creature this turn
/// if able."
#[test]
fn burning_tree_bloodscale_stops_a_block_or_forces_one() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[BURNING_TREE_BLOODSCALE])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Red, 3)
            .mana(P0, ManaType::Green, 3)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build()
    };
    let s = build();
    let b = bf(&s, P0, &BURNING_TREE_BLOODSCALE);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, b, "can't block this creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            b,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[b], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(bears, b)]).is_err());

    let s = build();
    let b = bf(&s, P0, &BURNING_TREE_BLOODSCALE);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, b, "blocks this creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            b,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[b], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[]).is_err(), "must block");
    assert!(try_declare_blocks(&s, P1, &[(bears, b)]).is_ok());
}

/// Burning-Tree Bloodscale: bloodthirst 1.
#[test]
fn burning_tree_bloodscale_has_bloodthirst() {
    let s = Scenario::new()
        .hand(P0, &[BURNING_TREE_BLOODSCALE, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 4)
        .mana(P0, ManaType::Green, 1)
        .build();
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
        &BURNING_TREE_BLOODSCALE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bf(&s, P0, &BURNING_TREE_BLOODSCALE)), Some(3));
}

/// Burning-Tree Shaman: "Whenever a player activates an ability that isn't a
/// mana ability, this creature deals 1 damage to that player." Either player;
/// mana abilities don't count.
#[test]
fn burning_tree_shaman_punishes_activations_but_not_mana_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[BURNING_TREE_SHAMAN, TORCH_DRAKE, PLAINS])
        .mana(P0, ManaType::Red, 2)
        .build();
    let plains = bf(&s, P0, &PLAINS);
    let i = s
        .abilities_of(plains)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let s = activate(&s, P0, plains, i, vec![], Payment::default()).unwrap();
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).life, 20);
    let drake = bf(&s, P0, &TORCH_DRAKE);
    let i = ability_index(&s, drake, "+1/+0");
    let s = settle(&activate(&s, P0, drake, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 19);
}

/// Castigate: "Target opponent reveals their hand. You choose a nonland card
/// from it and exile that card."
#[test]
fn castigate_exiles_a_nonland_card() {
    let s = Scenario::new()
        .hand(P0, &[CASTIGATE])
        .hand(P1, &[PLAINS, SHOCK])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CASTIGATE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = if s.pending.is_some() {
        let shock = s.find_in_hand(P1, &SHOCK).unwrap();
        choose(&s, P0, vec![shock])
    } else {
        s
    };
    assert!(s.find_in_hand(P1, &PLAINS).is_some(), "the land stays");
    assert_eq!(s.exile.len(), 1);
    assert!(s.find_in_hand(P1, &SHOCK).is_none());
}

/// Cerebral Vortex: "Target player draws two cards, then Cerebral Vortex
/// deals damage to that player equal to the number of cards they've drawn
/// this turn."
#[test]
fn cerebral_vortex_counts_the_targets_draws() {
    let s = Scenario::new()
        .hand(P0, &[CEREBRAL_VORTEX])
        .library(P1, &[PLAINS, PLAINS, PLAINS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CEREBRAL_VORTEX,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).hand.len(), 2);
    assert_eq!(s.player(P1).life, 18, "2 cards drawn this turn");
    assert_eq!(s.player(P0).life, 20);
}

/// Culling Sun: "Destroy each creature with mana value 3 or less."
#[test]
fn culling_sun_destroys_small_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P1, &[HILL_GIANT, GATE_HOUND])
        .hand(P0, &[CULLING_SUN])
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &CULLING_SUN, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_none());
    assert!(
        s.find_on_battlefield(P1, &GATE_HOUND).is_none(),
        "mana value 3"
    );
    assert!(
        s.find_on_battlefield(P1, &HILL_GIANT).is_some(),
        "mana value 4"
    );
}

/// Dune-Brood Nephilim: "Whenever this creature deals combat damage to a
/// player, create a 1/1 colorless Sand creature token for each land you
/// control."
#[test]
fn dune_brood_nephilim_makes_a_sand_per_land() {
    let s = Scenario::new()
        .battlefield(P0, &[DUNE_BROOD_NEPHILIM, PLAINS, FOREST, MOUNTAIN])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let n = bf(&s, P0, &DUNE_BROOD_NEPHILIM);
    let s = settle(&hit_unblocked(&s, n));
    let sand = tokens(&s, P0);
    assert_eq!(sand.len(), 3);
    assert_eq!((s.power(sand[0]), s.toughness(sand[0])), (Some(1), Some(1)));
}

/// Electrolyze: "Electrolyze deals 2 damage divided as you choose among one
/// or two targets. Draw a card."
#[test]
fn electrolyze_divides_two_damage_and_draws() {
    let s = Scenario::new()
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[ELECTROLYZE])
        .library(P0, &[PLAINS])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 2)
        .build();
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ELECTROLYZE,
        vec![Target::Object(lions), Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    assert_eq!(s.player(P1).life, 19);
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
}

/// Gelectrode: "{T}: This creature deals 1 damage to any target. Whenever you
/// cast an instant or sorcery spell, you may untap this creature."
#[test]
fn gelectrode_pings_and_untaps_on_a_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[GELECTRODE])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let g = bf(&s, P0, &GELECTRODE);
    let i = ability_index(&s, g, "1 damage");
    let s =
        resolve_top(&activate(&s, P0, g, i, vec![Target::Player(P1)], Payment::default()).unwrap());
    assert_eq!(s.player(P1).life, 19);
    assert!(s.object(g).unwrap().tapped);
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
        option(&s, P0, 1)
    } else {
        s
    };
    let s = settle(&s);
    assert!(!s.object(g).unwrap().tapped, "untapped");
}

/// Ghost Council of Orzhova: "When it enters, target opponent loses 1 life
/// and you gain 1 life. {1}, Sacrifice a creature: Exile it. Return it at the
/// beginning of the next end step."
#[test]
fn ghost_council_drains_and_blinks_itself() {
    let s = Scenario::new()
        .hand(P0, &[GHOST_COUNCIL_OF_ORZHOVA])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Black, 3)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &GHOST_COUNCIL_OF_ORZHOVA,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);
    let council = bf(&s, P0, &GHOST_COUNCIL_OF_ORZHOVA);
    let i = ability_index(&s, council, "Exile Ghost Council");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            council,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(bears)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(
        s.find_on_battlefield(P0, &GHOST_COUNCIL_OF_ORZHOVA)
            .is_none()
    );
    let s = advance_until(&s, |s| {
        s.find_on_battlefield(P0, &GHOST_COUNCIL_OF_ORZHOVA)
            .is_some()
    });
    assert_eq!(s.turn.step, Step::End);
}

/// Glint-Eye Nephilim: "Whenever this creature deals combat damage to a
/// player, draw that many cards. {1}, Discard a card: +1/+1 until end of
/// turn."
#[test]
fn glint_eye_nephilim_draws_that_many_and_pumps() {
    let s = Scenario::new()
        .battlefield(P0, &[GLINT_EYE_NEPHILIM])
        .hand(P0, &[SHOCK])
        .library(P0, &[PLAINS, PLAINS, PLAINS])
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Red, 1)
        .build();
    let n = bf(&s, P0, &GLINT_EYE_NEPHILIM);
    let i = ability_index(&s, n, "Discard a card");
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            n,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Discard(shock)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.power(n), Some(3));
    let s = settle(&hit_unblocked(&s, n));
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).hand.len(), 3, "drew three");
}

/// Ink-Treader Nephilim: "Whenever a player casts an instant or sorcery
/// spell, if that spell targets only this creature, copy the spell for each
/// other creature that spell could target."
#[test]
fn ink_treader_nephilim_copies_a_spell_aimed_only_at_it() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[INK_TREADER_NEPHILIM, GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let ink = bf(&s, P0, &INK_TREADER_NEPHILIM);
    let mut s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(ink)],
        Payment::from_pool(),
    );
    for _ in 0..12 {
        if s.stack.is_empty() && s.pending.is_none() {
            break;
        }
        s = if s.pending.is_some() {
            break;
        } else {
            resolve_top(&s)
        };
    }
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    assert_eq!(s.object(ink).unwrap().damage, 2);
}

/// Invoke the Firemind: "Choose one — Draw X cards; or it deals X damage to
/// any target." X = 2 for each mode.
#[test]
fn invoke_the_firemind_draws_or_deals_x() {
    let build = || {
        Scenario::new()
            .hand(P0, &[INVOKE_THE_FIREMIND])
            .library(P0, &[PLAINS, PLAINS, PLAINS])
            .mana(P0, ManaType::Blue, 4)
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    let s = build();
    let card = s.find_in_hand(P0, &INVOKE_THE_FIREMIND).unwrap();
    let s = resolve_top(
        &apply(
            &s,
            GameAction::cast(P0, card)
                .mode(0)
                .x(2)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
        .unwrap(),
    );
    assert_eq!(s.player(P0).hand.len(), 2);

    let s = build();
    let card = s.find_in_hand(P0, &INVOKE_THE_FIREMIND).unwrap();
    let s = resolve_top(
        &apply(
            &s,
            GameAction::cast(P0, card)
                .mode(1)
                .x(2)
                .targets(vec![Target::Player(P1)])
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 18);
}

/// Izzet Chronarch: "When this creature enters, return target instant or
/// sorcery card from your graveyard to your hand."
#[test]
fn izzet_chronarch_returns_an_instant_or_sorcery() {
    let s = Scenario::new()
        .graveyard(P0, &[SHOCK, GRIZZLY_BEARS])
        .hand(P0, &[IZZET_CHRONARCH])
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Red, 2)
        .build();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &IZZET_CHRONARCH,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a creature card isn't a legal target"
    );
    let s = choose_targets(&s, P0, vec![Target::Object(shock)]);
    let s = settle(&s);
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
}

/// Killer Instinct: "At the beginning of your upkeep, reveal the top card of
/// your library. If it's a creature card, put it onto the battlefield. That
/// creature gains haste until end of turn. Sacrifice it at the beginning of
/// the next end step." A noncreature stays on top (ruling).
#[test]
fn killer_instinct_puts_a_creature_onto_the_battlefield_for_a_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[KILLER_INSTINCT])
        .library(P0, &[SERRA_ANGEL, SHOCK])
        .unknown_library(P1, 10)
        .build();
    let s = settle(&to_upkeep(&s, 3));
    let angel = bf(&s, P0, &SERRA_ANGEL);
    assert!(s.has_keyword(angel, Keyword::Haste));
    let s = advance_until(&s, |s| s.find_on_battlefield(P0, &SERRA_ANGEL).is_none());
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());

    let s = Scenario::new()
        .battlefield(P0, &[KILLER_INSTINCT])
        .library(P0, &[SHOCK, SERRA_ANGEL])
        .unknown_library(P1, 10)
        .build();
    let s = settle(&to_upkeep(&s, 3));
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_none());
    assert!(find_in_library(&s, P0, &SHOCK).is_some());
}

/// Leap of Flame: "Replicate {U}{R}. Target creature gets +1/+0 and gains
/// flying and first strike until end of turn."
#[test]
fn leap_of_flame_grants_flying_and_first_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[LEAP_OF_FLAME])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LEAP_OF_FLAME,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(3));
    assert!(s.has_keyword(bears, Keyword::Flying));
    assert!(s.has_keyword(bears, Keyword::FirstStrike));
}

/// Niv-Mizzet, the Firemind: "Flying. Whenever you draw a card, Niv-Mizzet
/// deals 1 damage to any target. {T}: Draw a card."
#[test]
fn niv_mizzet_pings_for_each_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[NIV_MIZZET_THE_FIREMIND])
        .library(P0, &[PLAINS, PLAINS])
        .build();
    let niv = bf(&s, P0, &NIV_MIZZET_THE_FIREMIND);
    assert!(s.has_keyword(niv, Keyword::Flying));
    let i = ability_index(&s, niv, "Draw a card");
    let s = resolve_top(&activate(&s, P0, niv, i, vec![], Payment::default()).unwrap());
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Orzhov Pontiff: "When this creature enters or the creature it haunts
/// dies, choose one — Creatures you control get +1/+1 until end of turn; or
/// creatures you don't control get -1/-1 until end of turn."
#[test]
fn orzhov_pontiff_chooses_a_mode() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[SAVANNAH_LIONS])
            .hand(P0, &[ORZHOV_PONTIFF])
            .mana(P0, ManaType::White, 2)
            .mana(P0, ManaType::Black, 1)
            .build()
    };
    let s = build();
    let s = resolve_top(&cast(&s, P0, &ORZHOV_PONTIFF, vec![], Payment::from_pool()));
    let s = option(&s, P0, 0);
    let s = settle(&s);
    assert_eq!(s.power(bf(&s, P0, &GRIZZLY_BEARS)), Some(3));
    assert_eq!(s.power(bf(&s, P1, &SAVANNAH_LIONS)), Some(2));

    let s = build();
    let s = resolve_top(&cast(&s, P0, &ORZHOV_PONTIFF, vec![], Payment::from_pool()));
    let s = option(&s, P0, 1);
    let s = settle(&s);
    assert!(
        s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some(),
        "2/1 became 1/0"
    );
    assert_eq!(s.power(bf(&s, P0, &GRIZZLY_BEARS)), Some(2));
}

/// Pillory of the Sleepless: "Enchanted creature can't attack or block.
/// Enchanted creature has 'At the beginning of your upkeep, you lose 1
/// life.'" The creature's controller loses the life, not the Aura's.
#[test]
fn pillory_of_the_sleepless_stops_combat_and_drains_its_controller() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &PILLORY_OF_THE_SLEEPLESS, P1, &GRIZZLY_BEARS)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = settle(&to_upkeep(&s, 2));
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 20);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(try_declare_attack(&s, P1, &[bears], P0).is_err());
}

/// Rumbling Slum: "At the beginning of your upkeep, this creature deals 1
/// damage to each player."
#[test]
fn rumbling_slum_pings_each_player() {
    let s = Scenario::new()
        .battlefield(P0, &[RUMBLING_SLUM])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = settle(&to_upkeep(&s, 3));
    assert_eq!(s.player(P0).life, 19);
    assert_eq!(s.player(P1).life, 19);
}

/// Savage Twister: "Savage Twister deals X damage to each creature."
#[test]
fn savage_twister_hits_every_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[SAVAGE_TWISTER])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Green, 1)
        .build();
    let card = s.find_in_hand(P0, &SAVAGE_TWISTER).unwrap();
    let s = resolve_top(
        &apply(
            &s,
            GameAction::cast(P0, card)
                .x(2)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    assert_eq!(s.object(bf(&s, P0, &SERRA_ANGEL)).unwrap().damage, 2);
}

/// Scab-Clan Mauler: "Bloodthirst 2. Trample."
#[test]
fn scab_clan_mauler_has_bloodthirst_two_and_trample() {
    let s = Scenario::new()
        .hand(P0, &[SCAB_CLAN_MAULER, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Green, 1)
        .build();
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
        &SCAB_CLAN_MAULER,
        vec![],
        Payment::from_pool(),
    ));
    let m = bf(&s, P0, &SCAB_CLAN_MAULER);
    assert_eq!((s.power(m), s.toughness(m)), (Some(3), Some(3)));
    assert!(s.has_keyword(m, Keyword::Trample));
}

/// Schismotivate: "Target creature gets +4/+0 until end of turn. Another
/// target creature gets -4/-0 until end of turn."
#[test]
fn schismotivate_pumps_one_and_shrinks_another() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[SCHISMOTIVATE])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    assert!(
        try_cast(
            &s,
            P0,
            &SCHISMOTIVATE,
            vec![Target::Object(bears), Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "the second target must be another creature"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &SCHISMOTIVATE,
        vec![Target::Object(bears), Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(6));
    assert_eq!(s.power(giant), Some(-1));
}

/// Skarrgan Skybreaker: "Bloodthirst 3. {1}, Sacrifice this creature: It
/// deals damage equal to its power to any target."
#[test]
fn skarrgan_skybreaker_sacrifices_to_deal_its_power() {
    let s = Scenario::new()
        .hand(P0, &[SKARRGAN_SKYBREAKER, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 6)
        .mana(P0, ManaType::Green, 3)
        .build();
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
        &SKARRGAN_SKYBREAKER,
        vec![],
        Payment::from_pool(),
    ));
    let sky = bf(&s, P0, &SKARRGAN_SKYBREAKER);
    assert_eq!(s.power(sky), Some(6));
    let i = ability_index(&s, sky, "deals damage equal to its power");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            sky,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 11, "3 from the Bolt, 6 from it");
    assert!(s.find_in_graveyard(P0, &SKARRGAN_SKYBREAKER).is_some());
}

/// Souls of the Faultless: "Defender. Whenever this creature is dealt combat
/// damage, you gain that much life and attacking player loses that much
/// life."
#[test]
fn souls_of_the_faultless_drains_the_attacker() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SOULS_OF_THE_FAULTLESS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let souls = bf(&s, P0, &SOULS_OF_THE_FAULTLESS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = attack(&s, P1, &[giant], P0);
    let s = to_declare_blockers(&s);
    let s = block(&s, P0, souls, giant);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && !s.stack.is_empty()
    });
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 23);
    assert_eq!(s.player(P1).life, 17);
}

/// Burning-Tree Shaman: an opponent's activation damages that opponent, not
/// the Shaman's controller.
#[test]
fn burning_tree_shaman_damages_an_opponent_who_activates() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BURNING_TREE_SHAMAN])
        .battlefield(P1, &[TORCH_DRAKE])
        .mana(P1, ManaType::Red, 2)
        .build();
    let drake = bf(&s, P1, &TORCH_DRAKE);
    let i = ability_index(&s, drake, "+1/+0");
    let s = settle(&activate(&s, P1, drake, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 20);
}

/// Activates a modal ability (`ability`) with `mode`, paying from the pool.
fn cast_mode_ability(
    s: &GameState,
    source: ObjectId,
    ability: usize,
    mode: usize,
    targets: Vec<Target>,
) -> GameState {
    act(
        s,
        GameAction::activate(P0, source, ability)
            .mode(mode)
            .targets(targets)
            .payment(Payment::from_pool())
            .build(),
    )
}

/// Streetbreaker Wurm: a vanilla 6/4.
#[test]
fn streetbreaker_wurm_is_a_six_four() {
    let s = Scenario::new()
        .battlefield(P0, &[STREETBREAKER_WURM])
        .build();
    let w = bf(&s, P0, &STREETBREAKER_WURM);
    assert_eq!((s.power(w), s.toughness(w)), (Some(6), Some(4)));
}

/// Stitch in Time: "Flip a coin. If you win the flip, take an extra turn
/// after this one." Both outcomes occur over a few seeds.
#[test]
fn stitch_in_time_gives_an_extra_turn_only_on_a_win() {
    let mut seen = std::collections::BTreeSet::new();
    for seed in 1..=12u64 {
        let s = Scenario::new()
            .hand(P0, &[STITCH_IN_TIME])
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Red, 2)
            .seed(seed)
            .build();
        let s = resolve_top(&cast(&s, P0, &STITCH_IN_TIME, vec![], Payment::from_pool()));
        assert!(s.turn.extra_turns.len() <= 1);
        seen.insert(s.turn.extra_turns.len());
    }
    assert_eq!(seen.len(), 2, "wins and losses: {seen:?}");
}

/// Teysa, Orzhov Scion: "Sacrifice three white creatures: Exile target
/// creature. Whenever another black creature you control dies, create a 1/1
/// white Spirit creature token with flying."
#[test]
fn teysa_exiles_for_three_white_creatures() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                TEYSA_ORZHOV_SCION,
                SAVANNAH_LIONS,
                SERRA_ANGEL,
                COURIER_HAWK,
            ],
        )
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let teysa = bf(&s, P0, &TEYSA_ORZHOV_SCION);
    let giant = bf(&s, P1, &HILL_GIANT);
    let whites = [
        bf(&s, P0, &SAVANNAH_LIONS),
        bf(&s, P0, &SERRA_ANGEL),
        bf(&s, P0, &COURIER_HAWK),
    ];
    let i = ability_index(&s, teysa, "Exile target creature");
    assert!(
        activate(
            &s,
            P0,
            teysa,
            i,
            vec![Target::Object(giant)],
            Payment {
                additional: vec![
                    AdditionalCost::Sacrifice(whites[0]),
                    AdditionalCost::Sacrifice(whites[1])
                ],
                ..Payment::default()
            }
        )
        .is_err(),
        "two aren't enough"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            teysa,
            i,
            vec![Target::Object(giant)],
            Payment {
                additional: whites
                    .iter()
                    .map(|w| AdditionalCost::Sacrifice(*w))
                    .collect(),
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(s.exile.len(), 1);
}

/// Teysa: a black creature you control dying makes a Spirit; Teysa herself
/// doesn't ("another"), and a creature that isn't black doesn't either.
#[test]
fn teysa_makes_a_spirit_when_another_black_creature_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[TEYSA_ORZHOV_SCION, DAGGERCLAW_IMP, GRIZZLY_BEARS])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 3)
        .build();
    let teysa = bf(&s, P0, &TEYSA_ORZHOV_SCION);
    let imp = bf(&s, P0, &DAGGERCLAW_IMP);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = act(&s, GameAction::pass(P0));
    let s = settle(&resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )));
    assert!(tokens(&s, P0).is_empty(), "Bears aren't black");
    let s = act(&s, GameAction::pass(P0));
    let s = settle(&resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(imp)],
        Payment::from_pool(),
    )));
    assert_eq!(tokens(&s, P0).len(), 1);
    let s = act(&s, GameAction::pass(P0));
    let s = settle(&resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(teysa)],
        Payment::from_pool(),
    )));
    assert_eq!(tokens(&s, P0).len(), 1, "Teysa dying doesn't count");
}

/// Tibor and Lumia: "Whenever you cast a blue spell, target creature gains
/// flying until end of turn. Whenever you cast a red spell, Tibor and Lumia
/// deals 1 damage to each creature without flying."
#[test]
fn tibor_and_lumia_trigger_on_blue_and_red_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[TIBOR_AND_LUMIA, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL, SAVANNAH_LIONS])
        .hand(P0, &[LIGHTNING_BOLT, QUICKCHANGE])
        .library(P0, &[PLAINS, PLAINS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = cast(
        &s,
        P0,
        &QUICKCHANGE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    assert!(s.has_keyword(bears, Keyword::Flying));
    let s = settle(&s);
    let s = if s.pending.is_some() {
        option(&s, P0, 1 | 2)
    } else {
        s
    };
    let s = settle(&s);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    assert_eq!(s.object(bf(&s, P0, &TIBOR_AND_LUMIA)).unwrap().damage, 1);
    assert_eq!(
        s.object(bf(&s, P1, &SERRA_ANGEL)).unwrap().damage,
        0,
        "flying"
    );
}

/// Ulasht, the Hate Seed: "enters with a +1/+1 counter for each other red
/// creature you control and one for each other green creature you control"
/// (a red-green creature counts twice). Then "{1}, Remove a +1/+1 counter:
/// Choose one - 1 damage to target creature; or a 1/1 Saproling."
#[test]
fn ulasht_counts_red_and_green_creatures_and_uses_its_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT, GRIZZLY_BEARS, GIANT_SOLIFUGE])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[ULASHT_THE_HATE_SEED])
        .mana(P0, ManaType::Red, 4)
        .mana(P0, ManaType::Green, 2)
        .build();
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ULASHT_THE_HATE_SEED,
        vec![],
        Payment::from_pool(),
    ));
    let ulasht = bf(&s, P0, &ULASHT_THE_HATE_SEED);
    assert_eq!(s.power(ulasht), Some(4), "Giant 1 + Bears 1 + Solifuge 2");
    let i = ability_index(&s, ulasht, "Choose one");
    let s = resolve_top(&cast_mode_ability(
        &s,
        ulasht,
        i,
        0,
        vec![Target::Object(lions)],
    ));
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    assert_eq!(s.power(ulasht), Some(3));
    let s = resolve_top(&cast_mode_ability(&s, ulasht, i, 1, vec![]));
    assert_eq!(tokens(&s, P0).len(), 1);
    assert_eq!(s.power(ulasht), Some(2));
}

/// Witch-Maw Nephilim: "Whenever you cast a spell, you may put two +1/+1
/// counters on this creature. Whenever this creature attacks, it gains
/// trample until end of turn if its power is 10 or greater."
#[test]
fn witch_maw_nephilim_grows_and_tramples_at_ten() {
    let s = Scenario::new()
        .battlefield(P0, &[WITCH_MAW_NEPHILIM])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let w = bf(&s, P0, &WITCH_MAW_NEPHILIM);
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(s.power(w), Some(3));

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WITCH_MAW_NEPHILIM])
        .counters(P0, &WITCH_MAW_NEPHILIM, CounterKind::PlusOnePlusOne, 9)
        .build();
    let w = bf(&s, P0, &WITCH_MAW_NEPHILIM);
    let s = settle(&attack(&s, P0, &[w], P1));
    assert!(s.has_keyword(w, Keyword::Trample));

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WITCH_MAW_NEPHILIM])
        .counters(P0, &WITCH_MAW_NEPHILIM, CounterKind::PlusOnePlusOne, 8)
        .build();
    let w = bf(&s, P0, &WITCH_MAW_NEPHILIM);
    let s = settle(&attack(&s, P0, &[w], P1));
    assert!(!s.has_keyword(w, Keyword::Trample), "power 9");
}

/// Wreak Havoc: "This spell can't be countered. Destroy target artifact or
/// land."
#[test]
fn wreak_havoc_cannot_be_countered_and_destroys_an_artifact_or_land() {
    let s = Scenario::new()
        .battlefield(P1, &[ORNITHOPTER, MOUNTAIN, GRIZZLY_BEARS])
        .hand(P0, &[WREAK_HAVOC])
        .hand(P1, &[CANCEL])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 2)
        .mana(P1, ManaType::Blue, 3)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(
        try_cast(
            &s,
            P0,
            &WREAK_HAVOC,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let orni = bf(&s, P1, &ORNITHOPTER);
    let s = cast(
        &s,
        P0,
        &WREAK_HAVOC,
        vec![Target::Object(orni)],
        Payment::from_pool(),
    );
    let spell = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &CANCEL,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert!(
        s.find_on_battlefield(P1, &ORNITHOPTER).is_none(),
        "not countered"
    );
}

/// Yore-Tiller Nephilim: "Whenever this creature attacks, return target
/// creature card from your graveyard to the battlefield tapped and
/// attacking."
#[test]
fn yore_tiller_nephilim_returns_an_attacker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[YORE_TILLER_NEPHILIM])
        .graveyard(P0, &[GRIZZLY_BEARS, SHOCK])
        .build();
    let yore = bf(&s, P0, &YORE_TILLER_NEPHILIM);
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[yore], P1);
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = settle(&s);
    let back = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.object(back).unwrap().tapped);
    assert!(s.object(back).unwrap().is_attacking());
}

/// Debtors' Knell: "At the beginning of your upkeep, put target creature
/// card from a graveyard onto the battlefield under your control." Any
/// graveyard.
#[test]
fn debtors_knell_reanimates_from_any_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[DEBTORS_KNELL])
        .graveyard(P1, &[HILL_GIANT])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let giant = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
}

/// Giant Solifuge: "Trample; haste; shroud."
#[test]
fn giant_solifuge_has_trample_haste_and_shroud() {
    let s = Scenario::new()
        .battlefield(P0, &[GIANT_SOLIFUGE])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let g = bf(&s, P0, &GIANT_SOLIFUGE);
    assert!(s.has_keyword(g, Keyword::Trample));
    assert!(s.has_keyword(g, Keyword::Haste));
    assert!(
        try_cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Object(g)],
            Payment::from_pool()
        )
        .is_err(),
        "shroud stops even its controller"
    );
}

/// Gruul Guildmage: "{3}{R}, Sacrifice a land: This creature deals 2 damage to
/// target player or planeswalker. {3}{G}: Target creature gets +2/+2 until
/// end of turn."
#[test]
fn gruul_guildmage_pings_and_pumps() {
    let s = Scenario::new()
        .battlefield(P0, &[GRUUL_GUILDMAGE, MOUNTAIN, FOREST])
        .mana(P0, ManaType::Red, 4)
        .mana(P0, ManaType::Green, 4)
        .build();
    let g = bf(&s, P0, &GRUUL_GUILDMAGE);
    let land = bf(&s, P0, &MOUNTAIN);
    let i = ability_index(&s, g, "2 damage");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            g,
            i,
            vec![Target::Player(P1)],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(land)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 18);
    assert!(s.find_in_graveyard(P0, &MOUNTAIN).is_some());
    let i = ability_index(&s, g, "+2/+2");
    let s = resolve_top(
        &activate(&s, P0, g, i, vec![Target::Object(g)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(s.power(g), Some(4));
}

/// Izzet Guildmage: "{2}{U}: Copy target instant spell you control with mana
/// value 2 or less. {2}{R}: Copy target sorcery spell you control with mana
/// value 2 or less."
#[test]
fn izzet_guildmage_copies_a_cheap_instant() {
    let s = Scenario::new()
        .battlefield(P0, &[IZZET_GUILDMAGE])
        .hand(P0, &[SHOCK, SERRA_ANGEL])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let guildmage = bf(&s, P0, &IZZET_GUILDMAGE);
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let shock = s.stack[0].source_object();
    let i = ability_index(&s, guildmage, "instant spell");
    let mut s = activate(
        &s,
        P0,
        guildmage,
        i,
        vec![Target::Object(shock)],
        Payment::from_pool(),
    )
    .unwrap();
    for _ in 0..10 {
        if s.stack.is_empty() && s.pending.is_none() {
            break;
        }
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::NewTargets { .. },
                ..
            }) => choose_targets(&s, P0, vec![Target::Player(P1)]),
            _ => resolve_top(&s),
        };
    }
    assert_eq!(s.player(P1).life, 16, "the Shock and its copy");
}

/// Mourning Thrull: "Flying. Whenever this creature deals damage, you gain
/// that much life."
#[test]
fn mourning_thrull_gains_life_for_damage_dealt() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MOURNING_THRULL])
        .build();
    let t = bf(&s, P0, &MOURNING_THRULL);
    assert!(s.has_keyword(t, Keyword::Flying));
    let s = attack(&s, P0, &[t], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && !s.stack.is_empty()
    });
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);
}

/// Orzhov Guildmage: "{2}{W}: Target player gains 1 life. {2}{B}: Each player
/// loses 1 life."
#[test]
fn orzhov_guildmage_gains_and_drains() {
    let s = Scenario::new()
        .battlefield(P0, &[ORZHOV_GUILDMAGE])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Black, 3)
        .build();
    let g = bf(&s, P0, &ORZHOV_GUILDMAGE);
    let i = ability_index(&s, g, "gains 1 life");
    let s = resolve_top(
        &activate(&s, P0, g, i, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(s.player(P1).life, 21);
    let i = ability_index(&s, g, "Each player loses");
    let s = resolve_top(&activate(&s, P0, g, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 19);
    assert_eq!(s.player(P1).life, 20);
}

/// Petrahydrox: "When this creature becomes the target of a spell or ability,
/// return this creature to its owner's hand." Its ability resolves first; the
/// Shock then has no legal target (ruling).
#[test]
fn petrahydrox_bounces_itself_when_targeted() {
    let s = Scenario::new()
        .battlefield(P0, &[PETRAHYDROX])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let p = bf(&s, P0, &PETRAHYDROX);
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(p)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert!(s.find_in_hand(P0, &PETRAHYDROX).is_some());
    assert!(s.find_in_graveyard(P1, &SHOCK).is_some());
}

/// Wild Cantor: "Sacrifice this creature: Add one mana of any color."
#[test]
fn wild_cantor_sacrifices_for_mana() {
    let s = Scenario::new().battlefield(P0, &[WILD_CANTOR]).build();
    let c = bf(&s, P0, &WILD_CANTOR);
    let i = s
        .abilities_of(c)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let s = activate_for_mana(&s, P0, c, i, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert!(s.find_in_graveyard(P0, &WILD_CANTOR).is_some());
}
