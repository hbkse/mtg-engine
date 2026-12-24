//! Behaviour tests for the multicolor Wilds of Eldraine Commander (WOC) cards, each
//! checked against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// The player's permanents with this name (tokens too).
fn named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| s.characteristics(*id).unwrap().name == name)
        .collect()
}

/// Brenard, Ginger Sculptor: "Whenever another nontoken creature you control
/// dies, you may exile it. If you do, create a token that's a copy of that
/// creature, except it's a 1/1 Food Golem artifact creature in addition to its
/// other types and it has '{2}, {T}, Sacrifice this token: You gain 3 life.'"
/// "Each creature you control that's a Food or a Golem gets +2/+2 and has
/// trample."
#[test]
fn brenard_bakes_the_dead() {
    let s = Scenario::new()
        .battlefield(P0, &[BRENARD_GINGER_SCULPTOR, GRIZZLY_BEARS])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let brenard = bf(&s, P0, &BRENARD_GINGER_SCULPTOR);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&play(&s, P0, &SHOCK, vec![Target::Object(bears)]));
    let declined = option(&s, P0, 0);
    assert!(declined.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(named(&declined, P0, "Grizzly Bears").is_empty());

    let s = option(&s, P0, 1);
    exiled(&s, &GRIZZLY_BEARS);
    let token = named(&s, P0, "Grizzly Bears")[0];
    assert_eq!(pt(&s, token), (3, 3), "1/1 and +2/+2");
    assert_eq!(pt(&s, brenard), (3, 3), "neither a Food nor a Golem");
    assert!(s.has_keyword(token, Keyword::Trample));
    let c = s.characteristics(token).unwrap();
    assert!(c.is_creature() && c.has_type(CardType::Artifact));
    for t in ["Bear", "Food", "Golem"] {
        assert!(c.has_subtype(t), "{t}");
    }
    // Once it can use {T} (rule 302.6), it's eaten.
    let mut s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    s.players[0].mana_pool.add(ManaType::Colorless, 2);
    let i = ability_index(&s, token, "You gain 3 life");
    let life = s.player(P0).life;
    let s = resolve_top(&activate(&s, P0, token, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, life + 3);
    // A token dying doesn't trigger it.
    assert!(s.object(token).is_none() && s.stack.is_empty());
}

/// Ellivere of the Wild Court: "Whenever Ellivere enters or attacks, create a
/// Virtuous Role token attached to another target creature you control."
/// (Enchanted creature gets +1/+1 for each enchantment you control.) "Whenever
/// an enchanted creature you control deals combat damage to a player, draw a
/// card."
#[test]
fn ellivere_crowns_a_creature_as_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[ELLIVERE_OF_THE_WILD_COURT])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 3)
        .battlefield(P0, &[GRIZZLY_BEARS, SERRA_ANGEL, BITTERBLOSSOM])
        .battlefield(P1, &[HILL_GIANT, BITTERBLOSSOM])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = play(&s, P0, &ELLIVERE_OF_THE_WILD_COURT, vec![]);
    for wrong in [
        bf(&s, P0, &ELLIVERE_OF_THE_WILD_COURT),
        bf(&s, P1, &HILL_GIANT),
    ] {
        let answer = GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(wrong)],
        };
        assert!(apply(&s, answer, &ApplyFlags::NONE).is_err());
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    let role = named(&s, P0, "Virtuous")[0];
    assert_eq!(s.object(role).unwrap().attached_to, Some(bears));
    assert_eq!(pt(&s, bears), (4, 4), "Bitterblossom and the Role itself");
}

/// Attacking makes another Role, which replaces the first; the enchanted
/// creature's combat damage draws a card, another's doesn't.
#[test]
fn ellivere_attacks_and_draws() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ELLIVERE_OF_THE_WILD_COURT, GRIZZLY_BEARS])
        .attached(P0, &FLIGHT, P0, &GRIZZLY_BEARS)
        .unknown_library(P0, 5)
        .build();
    let ellivere = bf(&s, P0, &ELLIVERE_OF_THE_WILD_COURT);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[ellivere, bears], P1);
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Object(bears)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!(pt(&s, bears), (4, 4), "Flight and the Role");
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.player(P1).life, 12);
    assert_eq!(s.stack.len(), 1, "Ellivere isn't enchanted");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Gylwain, Casting Director: "Whenever Gylwain or another nontoken creature
/// you control enters, choose one — Create a Royal / Sorcerer / Monster Role
/// token attached to that creature."
#[test]
fn gylwain_gives_everyone_a_role() {
    let s = Scenario::new()
        .hand(
            P0,
            &[GYLWAIN_CASTING_DIRECTOR, GRIZZLY_BEARS, DRAGON_FODDER],
        )
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = cast(
        &s,
        P0,
        &GYLWAIN_CASTING_DIRECTOR,
        vec![],
        Payment {
            // Keep the red mana.
            ..Payment::from_pool()
        },
    );
    let s = resolve_top(&s);
    let gylwain = bf(&s, P0, &GYLWAIN_CASTING_DIRECTOR);
    for (mode, role) in ["Royal", "Sorcerer", "Monster"].into_iter().enumerate() {
        let s = resolve_top(&option(&s, P0, mode));
        let token = named(&s, P0, role);
        assert_eq!(token.len(), 1, "{role}");
        assert_eq!(s.object(token[0]).unwrap().attached_to, Some(gylwain));
        assert_eq!(pt(&s, gylwain), (3, 4));
        assert_eq!(s.has_keyword(gylwain, Keyword::Trample), role == "Monster");
    }
}

/// Another nontoken creature of yours; not a token, not an opponent's.
#[test]
fn gylwain_watches_nontoken_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GYLWAIN_CASTING_DIRECTOR])
        .hand(P0, &[GRIZZLY_BEARS, DRAGON_FODDER])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 2)
        .build();
    let fodder = play(&s, P0, &DRAGON_FODDER, vec![]);
    assert!(fodder.stack.is_empty() && fodder.pending.is_none());
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    let s = resolve_top(&option(&s, P0, 2));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, bears), (3, 3));
    assert!(s.has_keyword(bears, Keyword::Trample));
}

/// Korvold, Gleeful Glutton: "This spell costs {1} less to cast for each card
/// type among permanents you've sacrificed this turn."
#[test]
fn korvold_costs_less_for_the_types_sacrificed() {
    let sacrificed = |fodder: &[OracleId]| {
        let mut s = Scenario::new()
            .battlefield(P0, &[ASHNODS_ALTAR])
            .battlefield(P0, fodder)
            .hand(P0, &[KORVOLD_GLEEFUL_GLUTTON])
            .build();
        for card in fodder {
            let altar = bf(&s, P0, &ASHNODS_ALTAR);
            let it = bf(&s, P0, card);
            s = activate(&s, P0, altar, 0, vec![], sacrificing(it)).unwrap();
        }
        s.players[0].mana_pool = Default::default();
        s
    };
    let castable = |s: &GameState, generic: u32| {
        let mut s = s.clone();
        for m in [ManaType::Black, ManaType::Red, ManaType::Green] {
            s.players[0].mana_pool.add(m, 1);
        }
        s.players[0].mana_pool.add(ManaType::Colorless, generic);
        try_cast(
            &s,
            P0,
            &KORVOLD_GLEEFUL_GLUTTON,
            vec![],
            Payment::from_pool(),
        )
        .is_ok()
    };
    let s = sacrificed(&[]);
    assert!(castable(&s, 5) && !castable(&s, 4));
    // Two creatures: one type.
    let s = sacrificed(&[GRIZZLY_BEARS, SERRA_ANGEL]);
    assert!(castable(&s, 4) && !castable(&s, 3));
    // An artifact creature too: two types.
    let s = sacrificed(&[GRIZZLY_BEARS, ORNITHOPTER]);
    assert!(castable(&s, 3) && !castable(&s, 2));
}

/// Korvold: "Whenever Korvold deals combat damage to a player, put X +1/+1
/// counters on Korvold and draw X cards, where X is the number of permanent
/// types among cards in your graveyard."
#[test]
fn korvold_feasts_on_permanent_types() {
    let s = Scenario::new()
        .battlefield(P0, &[KORVOLD_GLEEFUL_GLUTTON])
        .graveyard(
            P0,
            // Creature, artifact and land; an instant isn't a permanent
            // type.
            &[GRIZZLY_BEARS, ORNITHOPTER, FOREST, SHOCK],
        )
        .graveyard(P1, &[BITTERBLOSSOM])
        .unknown_library(P0, 5)
        .build();
    let korvold = bf(&s, P0, &KORVOLD_GLEEFUL_GLUTTON);
    let s = resolve_top(&hit_unblocked(&s, korvold));
    assert_eq!(pt(&s, korvold), (7, 7));
    assert_eq!(s.player(P0).hand.len(), 3);
}

/// Tegwyll, Duke of Splendor: "Other Faeries you control get +1/+1. Whenever
/// another Faerie you control dies, you draw a card and you lose 1 life."
#[test]
fn tegwyll_leads_and_mourns_faeries() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                TEGWYLL_DUKE_OF_SPLENDOR,
                FAERIE_MISCREANT,
                FAERIE_MISCREANT,
                GRIZZLY_BEARS,
            ],
        )
        .battlefield(P1, &[FAERIE_MISCREANT])
        .hand(P0, &[WRATH_OF_GOD, MURDER])
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Black, 3)
        .unknown_library(P0, 5)
        .build();
    let tegwyll = bf(&s, P0, &TEGWYLL_DUKE_OF_SPLENDOR);
    let faerie = bf(&s, P0, &FAERIE_MISCREANT);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, faerie), (2, 2));
    assert_eq!(pt(&s, bf(&s, P1, &FAERIE_MISCREANT)), (1, 1));
    assert_eq!((pt(&s, tegwyll), pt(&s, bears)), ((2, 3), (2, 2)));

    let after = resolve_stack(&play(&s, P0, &MURDER, vec![Target::Object(faerie)]));
    assert_eq!(
        (after.player(P0).hand.len(), after.player(P0).life),
        (2, 19)
    );
    let after = resolve_stack(&play(&s, P0, &MURDER, vec![Target::Object(bears)]));
    assert_eq!(after.player(P0).life, 20);

    // Ruling: dying together with other Faeries, it triggers for each.
    let s = resolve_stack(&play(&s, P0, &WRATH_OF_GOD, vec![]));
    assert_eq!((s.player(P0).hand.len(), s.player(P0).life), (3, 18));
}

/// Rule 700.4: a permanent of any type dies. Bitterblossom is a Faerie.
#[test]
fn tegwyll_mourns_a_faerie_enchantment() {
    let raze = CardDefinition::instant(OracleId::new("test-raze"), "Raze", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent())],
        Effect::Destroy(Objects::Target(0)),
    );
    let s = Scenario::new()
        .battlefield(P0, &[TEGWYLL_DUKE_OF_SPLENDOR, BITTERBLOSSOM])
        .card_in_hand(P0, raze)
        .unknown_library(P0, 5)
        .build();
    let blossom = bf(&s, P0, &BITTERBLOSSOM);
    let s = cast_from(
        &s,
        P0,
        s.player(P0).hand[0],
        vec![Target::Object(blossom)],
        Payment::default(),
    )
    .unwrap();
    let s = resolve_stack(&s);
    assert_eq!((s.player(P0).hand.len(), s.player(P0).life), (1, 19));
}

/// Korvold: a sacrificed token counts, though it no longer exists.
#[test]
fn korvold_counts_a_sacrificed_token() {
    let s = Scenario::new()
        .permanent(P0, cards::token(&cards::token_ids::TREASURE).unwrap())
        .hand(P0, &[KORVOLD_GLEEFUL_GLUTTON])
        .build();
    let treasure = s.find_on_battlefield_named(P0, "Treasure Token").unwrap();
    let s = activate_for_mana(&s, P0, treasure, 0, Payment::default(), ManaType::Black).unwrap();
    let paid = |generic: u32| {
        let mut s = s.clone();
        s.players[0].mana_pool = Default::default();
        for m in [ManaType::Black, ManaType::Red, ManaType::Green] {
            s.players[0].mana_pool.add(m, 1);
        }
        s.players[0].mana_pool.add(ManaType::Colorless, generic);
        try_cast(
            &s,
            P0,
            &KORVOLD_GLEEFUL_GLUTTON,
            vec![],
            Payment::from_pool(),
        )
        .is_ok()
    };
    assert!(paid(4) && !paid(3), "an artifact: one type");
}

/// Alela, Cunning Conqueror: "Whenever you cast your first spell during each
/// opponent's turn, create a 1/1 black Faerie Rogue creature token with
/// flying." Not the second, nor one on your own turn.
#[test]
fn alela_makes_a_faerie_for_the_first_spell_on_an_opponents_turn() {
    let position = |active: PlayerId| {
        Scenario::new()
            .turn(3)
            .active_player(active)
            .battlefield(P0, &[ALELA_CUNNING_CONQUEROR])
            .hand(P0, &[OPT, OPT])
            .mana(P0, ManaType::Blue, 2)
            .unknown_library(P0, 5)
            .build()
    };
    let opt = |s: &GameState| cast(s, P0, &OPT, vec![], Payment::from_pool());
    assert_eq!(opt(&position(P0)).stack.len(), 1, "your own turn");
    let s = opt(&act(&position(P1), GameAction::pass(P1)));
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let rogue = named(&s, P0, "Faerie Rogue Token");
    assert_eq!(rogue.len(), 1);
    assert_eq!(pt(&s, rogue[0]), (1, 1));
    assert!(s.has_keyword(rogue[0], Keyword::Flying));
    let s = opt(&act(&s, GameAction::pass(P1)));
    assert_eq!(s.stack.len(), 2, "two Opts: the second made nothing");
}

/// Alela: "Whenever one or more Faeries you control deal combat damage to a
/// player, goad target creature that player controls." Once for several
/// Faeries (ruling), not for another creature.
#[test]
fn alela_goads_once_for_the_faeries_that_connect() {
    let s = Scenario::new()
        .turn(3)
        .battlefield(P0, &[ALELA_CUNNING_CONQUEROR, FAERIE_MISCREANT, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let alela = bf(&s, P0, &ALELA_CUNNING_CONQUEROR);
    let miscreant = bf(&s, P0, &FAERIE_MISCREANT);
    let cub = bf(&s, P0, &BEAR_CUB);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let after = hit_unblocked(&s, cub);
    assert!(
        after.stack.is_empty() && after.pending.is_none(),
        "no Faerie"
    );
    let s = attack(&to_declare_attackers(&s), P0, &[alela, miscreant], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert_eq!(s.player(P1).life, 17);
    let mine = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(cub)],
    };
    assert!(apply(&s, mine, &ApplyFlags::NONE).is_err(), "that player's");
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    assert_eq!(s.stack.len(), 1, "once");
    let s = resolve_top(&s);
    assert_eq!(s.goaders(bears), vec![P0]);
    assert!(s.goaders(bf(&s, P1, &HILL_GIANT)).is_empty());
    let s = to_declare_attackers(&s);
    assert_eq!(s.turn.active_player, P1);
    assert!(try_declare_attack(&s, P1, &[], P0).is_err());
    attack(&s, P1, &[bears], P0);
}
