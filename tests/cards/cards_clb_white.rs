//! Behaviour tests for the white Battle for Baldur's Gate (CLB) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::effect::CardDestination;
use mtg_engine::mechanics::dungeon::UNDERCITY;
use mtg_engine::*;

/// A runtime instant for {0}, to put in a hand.
fn free_instant(name: &str, targets: Vec<TargetSpec>, effect: Effect) -> CardDefinition {
    CardDefinition::instant(OracleId::new(format!("test-{name}")), name, "{0}")
        .spell(targets, effect)
}

/// "Destroy target permanent", for {0}.
fn vindicate() -> CardDefinition {
    free_instant(
        "Vindicate It",
        vec![TargetSpec::permanent()],
        Effect::Destroy(Objects::Target(0)),
    )
}

/// A runtime creature with these creature types.
fn creature_of(name: &str, types: &[&str], power: i32, toughness: i32) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{1}",
        types,
        power,
        toughness,
    )
}

/// `player` casts the card of this name in their hand, paying from the pool.
fn cast_named(
    s: &GameState,
    player: PlayerId,
    name: &str,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand_named(player, name).unwrap();
    cast_from(s, player, card, targets, Payment::from_pool())
}

/// The same, and it resolves.
fn play_named(s: &GameState, player: PlayerId, name: &str, targets: Vec<Target>) -> GameState {
    resolve_top(&cast_named(s, player, name, targets).unwrap())
}

/// The player's permanents of this name, or tokens of this subtype alone
/// (rule 111.4: "Soldier Token").
fn all_named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| face_name(s, *id).trim_end_matches(" Token") == name)
        .collect()
}

fn the(s: &GameState, player: PlayerId, name: &str) -> ObjectId {
    all_named(s, player, name)[0]
}

/// The next d20 rolled comes up `natural`.
fn rig(s: &GameState, natural: u64) -> GameState {
    let seed = (0..10_000u64)
        .find(|seed| mtg_engine::rng::Rng::new(*seed).below(20) + 1 == natural)
        .unwrap();
    let mut s = s.clone();
    s.rng = mtg_engine::rng::Rng::new(seed);
    s
}

/// Resolves everything on the stack, stopping at a decision.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn refused(s: &GameState, action: GameAction) -> bool {
    apply(s, action, &ApplyFlags::NONE).is_err()
}

fn cant_choose(s: &GameState, player: PlayerId, objects: Vec<ObjectId>) -> bool {
    refused(s, GameAction::ChooseObjects { player, objects })
}

fn cant_target(s: &GameState, player: PlayerId, target: ObjectId) -> bool {
    refused(
        s,
        GameAction::ChooseTargets {
            player,
            targets: vec![Target::Object(target)],
        },
    )
}

/// Declares each `(attacker, what it attacks)`.
fn attack_each(s: &GameState, player: PlayerId, attacks: &[(ObjectId, AttackTarget)]) -> GameState {
    let attacks = attacks
        .iter()
        .map(|(attacker, target)| AttackDeclaration {
            attacker: *attacker,
            target: *target,
        })
        .collect();
    act(s, GameAction::declare_attackers(player, attacks).build())
}

/// Combat goes on with no blocks, until damage has been dealt.
fn to_damage(s: &GameState) -> GameState {
    advance_until(s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    })
}

/// To the active player's end step, its triggers on the stack.
fn to_end_step(s: &GameState) -> GameState {
    advance_until(s, |s| {
        s.turn.step == Step::End && (s.priority.is_some() || s.pending.is_some())
    })
}

fn plus_ones(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

// ----- Abdel Adrian, Gorion's Ward -------------------------------------------

/// Any number of your other nonland permanents, tokens included, and a
/// Soldier for each; the cards come back when he leaves, not the token.
#[test]
fn abdel_adrian_trades_permanents_for_soldiers() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS, SOL_RING, PLAINS])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[RAISE_THE_ALARM, ABDEL_ADRIAN_GORIONS_WARD])
            .card_in_hand(P0, vindicate()),
        P0,
    )
    .build();
    let s = play(&s, P0, &RAISE_THE_ALARM, vec![]);
    let s = resolve_top(&play(&s, P0, &ABDEL_ADRIAN_GORIONS_WARD, vec![]));
    let (bears, ring) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &SOL_RING));
    let abdel = bf(&s, P0, &ABDEL_ADRIAN_GORIONS_WARD);
    let soldier = the(&s, P0, "Soldier");
    for never in [abdel, bf(&s, P0, &PLAINS), bf(&s, P1, &HILL_GIANT)] {
        assert!(cant_choose(&s, P0, vec![never]));
    }
    let s = choose(&s, P0, vec![bears, ring, soldier]);
    assert_eq!(exiled_owned_by(&s, P0).len(), 2);
    assert_eq!(all_named(&s, P0, "Soldier").len(), 1 + 3);
    let s = play_named(&s, P0, "Vindicate It", vec![Target::Object(abdel)]);
    bf(&s, P0, &GRIZZLY_BEARS);
    bf(&s, P0, &SOL_RING);
    assert_eq!(all_named(&s, P0, "Soldier").len(), 4);
}

/// Ruling: if he left before the ability resolves, nothing is exiled and
/// there are no Soldiers.
#[test]
fn abdel_adrian_gone_first_exiles_nothing() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .hand(P0, &[ABDEL_ADRIAN_GORIONS_WARD])
            .card_in_hand(P0, vindicate()),
        P0,
    )
    .build();
    let s = play(&s, P0, &ABDEL_ADRIAN_GORIONS_WARD, vec![]);
    let abdel = bf(&s, P0, &ABDEL_ADRIAN_GORIONS_WARD);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = play_named(&s, P0, "Vindicate It", vec![Target::Object(abdel)]);
    let mut s = resolve_top(&s);
    if s.pending.is_some() {
        s = choose(&s, P0, vec![bears]);
    }
    assert!(s.object(bears).is_some());
    assert!(all_named(&s, P0, "Soldier").is_empty());
}

// ----- Ancient Gold Dragon ----------------------------------------------------

/// As many Faerie Dragons as the d20 says.
#[test]
fn ancient_gold_dragon_makes_the_result_in_faerie_dragons() {
    let s = Scenario::new()
        .battlefield(P0, &[ANCIENT_GOLD_DRAGON])
        .build();
    let s = hit_unblocked(&s, bf(&s, P0, &ANCIENT_GOLD_DRAGON));
    let s = resolve_top(&rig(&s, 13));
    let dragons = all_named(&s, P0, "Faerie Dragon");
    assert_eq!(dragons.len(), 13);
    assert_eq!(pt(&s, dragons[0]), (1, 1));
    assert!(s.has_keyword(dragons[0], Keyword::Flying));
}

// ----- Archivist of Oghma -----------------------------------------------------

/// An opponent's search of their own library, not yours.
#[test]
fn archivist_of_oghma_sees_opponents_search() {
    let tutor = || {
        free_instant(
            "Tutor",
            vec![],
            Effect::search_library(ObjectFilter::card_in_library(), 1, CardDestination::Hand),
        )
    };
    let s = Scenario::new()
        .battlefield(P0, &[ARCHIVIST_OF_OGHMA])
        .library(P0, &[FOREST, FOREST, FOREST])
        .library(P1, &[ISLAND, ISLAND])
        .card_in_hand(P0, tutor())
        .card_in_hand(P1, tutor())
        .build();
    let s = play_named(&s, P0, "Tutor", vec![]);
    let mine = s.player(P0).library[0];
    let s = choose(&s, P0, vec![mine]);
    assert!(s.stack.is_empty());
    let s = act(&s, GameAction::pass(P0));
    let s = play_named(&s, P1, "Tutor", vec![]);
    let theirs = s.player(P1).library[0];
    let s = resolve_top(&choose(&s, P1, vec![theirs]));
    assert_eq!(s.player(P0).life, 21);
    assert_eq!(s.player(P0).hand.len(), 2);
}

// ----- Ascend from Avernus ----------------------------------------------------

/// Creature and planeswalker cards of mana value X or less from your
/// graveyard alone; the spell is exiled.
#[test]
fn ascend_from_avernus_returns_small_creatures_and_planeswalkers() {
    let s = plenty(
        Scenario::new()
            .graveyard(
                P0,
                &[GRIZZLY_BEARS, LILIANA_OF_THE_VEIL, HILL_GIANT, SOL_RING],
            )
            .graveyard(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[ASCEND_FROM_AVERNUS]),
        P0,
    )
    .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &ASCEND_FROM_AVERNUS,
        vec![],
        3,
        Payment::from_pool(),
    ));
    bf(&s, P0, &GRIZZLY_BEARS);
    bf(&s, P0, &LILIANA_OF_THE_VEIL);
    assert_eq!(s.player(P0).graveyard.len(), 2);
    assert_eq!(s.player(P1).graveyard.len(), 1);
    exiled(&s, &ASCEND_FROM_AVERNUS);
}

// ----- Astral Confrontation ---------------------------------------------------

/// {1} less for the opponent you're attacking (rule 508.6), however many
/// creatures attack them; not for one whose planeswalker you attack.
#[test]
fn astral_confrontation_costs_less_against_an_attacked_player() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[GRIZZLY_BEARS, GRIZZLY_BEARS, PLAINS, PLAINS, PLAINS, PLAINS],
        )
        .permanent(P1, test_jace())
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[ASTRAL_CONFRONTATION])
        .build();
    let bears = all_named(&s, P0, "Grizzly Bears");
    let plains = all_named(&s, P0, "Plains");
    let giant = bf(&s, P1, &HILL_GIANT);
    let jace = the(&s, P1, "Test Jace");
    let cast_with = |s: &GameState, lands: usize| {
        try_cast(
            s,
            P0,
            &ASTRAL_CONFRONTATION,
            vec![Target::Object(giant)],
            Payment::tap(&plains[..lands]),
        )
    };
    let at_jace = attack_each(&s, P0, &[(bears[0], AttackTarget::Planeswalker(jace))]);
    assert!(cast_with(&at_jace, 4).is_err());
    let s = attack(&s, P0, &bears, P1);
    assert!(cast_with(&s, 3).is_err());
    let s = resolve_top(&cast_with(&s, 4).unwrap());
    exiled(&s, &HILL_GIANT);
}

// ----- Bane's Invoker ---------------------------------------------------------

#[test]
fn banes_invoker_lifts_two_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[BANES_INVOKER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 8)
        .build();
    let (invoker, bears) = (bf(&s, P0, &BANES_INVOKER), bf(&s, P0, &GRIZZLY_BEARS));
    let both = vec![Target::Object(invoker), Target::Object(bears)];
    let s = resolve_top(&use_ability(&s, P0, &BANES_INVOKER, "Wind Walk", both).unwrap());
    for id in [invoker, bears] {
        assert_eq!(pt(&s, id), (4, 4));
        assert!(s.has_keyword(id, Keyword::Flying));
    }
}

// ----- Banishment -------------------------------------------------------------

/// The target and your opponents' others of that name, until it leaves.
#[test]
fn banishment_exiles_every_copy_until_it_leaves() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[GRIZZLY_BEARS, GRIZZLY_BEARS, HILL_GIANT, FOREST])
            .hand(P0, &[BANISHMENT])
            .card_in_hand(P0, vindicate()),
        P0,
    )
    .build();
    let s = play(&s, P0, &BANISHMENT, vec![]);
    assert!(cant_target(&s, P0, bf(&s, P0, &GRIZZLY_BEARS)));
    assert!(cant_target(&s, P0, bf(&s, P1, &FOREST)));
    let target = Target::Object(bf(&s, P1, &GRIZZLY_BEARS));
    let s = resolve_top(&choose_targets(&s, P0, vec![target]));
    assert!(all_named(&s, P1, "Grizzly Bears").is_empty());
    bf(&s, P0, &GRIZZLY_BEARS);
    bf(&s, P1, &HILL_GIANT);
    let banishment = Target::Object(bf(&s, P0, &BANISHMENT));
    let s = play_named(&s, P0, "Vindicate It", vec![banishment]);
    assert_eq!(all_named(&s, P1, "Grizzly Bears").len(), 2);
}

/// Rule 201.2a: a target with no name has no namesakes, and is exiled
/// itself all the same.
#[test]
fn banishment_exiles_a_nameless_target() {
    let hide = free_instant(
        "Hide It",
        vec![TargetSpec::creature()],
        Effect::TurnFaceDown(Objects::Target(0)),
    );
    let s = plenty(
        Scenario::new()
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[BANISHMENT])
            .card_in_hand(P0, hide),
        P0,
    )
    .build();
    let bears = Target::Object(bf(&s, P1, &GRIZZLY_BEARS));
    let s = play_named(&s, P0, "Hide It", vec![bears]);
    let s = play(&s, P0, &BANISHMENT, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![bears]));
    exiled(&s, &GRIZZLY_BEARS);
}

// ----- Beckoning Will-o'-Wisp -------------------------------------------------

/// Once an opponent has been chosen, creatures attacking them get +1/+0,
/// not those attacking you.
#[test]
fn beckoning_will_o_wisp_lures_attackers() {
    let s = Scenario::new()
        .battlefield(P0, &[BECKONING_WILL_O_WISP, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P1, 5)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = attack(&to_declare_attackers(&s), P0, &[bears], P1);
    assert_eq!(pt(&s, bears), (3, 2));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert_eq!(pt(&s, bears), (2, 2));
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = attack(&s, P1, &[giant], P0);
    assert_eq!(pt(&s, giant), (3, 3));
}

/// Nobody has been chosen before the ability resolves.
#[test]
fn beckoning_will_o_wisp_chooses_first() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BECKONING_WILL_O_WISP, GRIZZLY_BEARS])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&attack(&s, P0, &[bears], P1), bears), (2, 2));
}

// ----- Blessed Hippogriff -----------------------------------------------------

/// It gives another attacker flying; as an Adventure, indestructible, and
/// then the creature may be cast from exile.
#[test]
fn blessed_hippogriff_and_tyrs_blessing() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[BLESSED_HIPPOGRIFF_TYRS_BLESSING, GRIZZLY_BEARS])
            .hand(P0, &[BLESSED_HIPPOGRIFF_TYRS_BLESSING])
            .card_in_hand(P0, vindicate()),
        P0,
    )
    .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let hippogriff = bf(&s, P0, &BLESSED_HIPPOGRIFF_TYRS_BLESSING);
    let card = s
        .find_in_hand(P0, &BLESSED_HIPPOGRIFF_TYRS_BLESSING)
        .unwrap();
    let blessed = resolve_top(
        &cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let blessed = play_named(&blessed, P0, "Vindicate It", vec![Target::Object(bears)]);
    assert!(blessed.object(bears).is_some());
    let card = exiled(&blessed, &BLESSED_HIPPOGRIFF_TYRS_BLESSING);
    let both = resolve_top(&cast_from(&blessed, P0, card, vec![], Payment::from_pool()).unwrap());
    assert_eq!(all_named(&both, P0, "Blessed Hippogriff").len(), 2);

    let s = attack(&to_declare_attackers(&s), P0, &[hippogriff, bears], P1);
    assert!(cant_target(&s, P0, hippogriff));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.has_keyword(bears, Keyword::Flying));
}

// ----- Contraband Livestock ---------------------------------------------------

/// Each row of its table, for the exiled creature's controller.
#[test]
fn contraband_livestock_swaps_a_creature_for_an_animal() {
    for (natural, animal, size) in [
        (1, "Ox", (4, 4)),
        (9, "Ox", (4, 4)),
        (10, "Boar", (2, 2)),
        (19, "Boar", (2, 2)),
        (20, "Goat", (0, 1)),
    ] {
        let s = plenty(
            Scenario::new()
                .battlefield(P1, &[HILL_GIANT])
                .hand(P0, &[CONTRABAND_LIVESTOCK]),
            P0,
        )
        .build();
        let giant = Target::Object(bf(&s, P1, &HILL_GIANT));
        let s = play(&rig(&s, natural), P0, &CONTRABAND_LIVESTOCK, vec![giant]);
        exiled(&s, &HILL_GIANT);
        assert_eq!(pt(&s, the(&s, P1, animal)), size, "{natural}");
    }
}

// ----- Crystal Dragon ---------------------------------------------------------

/// Rob the Hoard: an artifact, enchantment or legendary card of yours.
#[test]
fn rob_the_hoard_returns_treasures_and_legends() {
    let s = plenty(
        Scenario::new()
            .graveyard(P0, &[SOL_RING, BANISHMENT, RASAAD_YN_BASHIR, GRIZZLY_BEARS])
            .graveyard(P1, &[SOL_RING])
            .hand(P0, &[CRYSTAL_DRAGON_ROB_THE_HOARD]),
        P0,
    )
    .build();
    let card = s.find_in_hand(P0, &CRYSTAL_DRAGON_ROB_THE_HOARD).unwrap();
    let rob = |target| {
        cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(target)],
            Payment::from_pool(),
        )
    };
    for id in [SOL_RING, BANISHMENT, RASAAD_YN_BASHIR] {
        let s = resolve_top(&rob(s.find_in_graveyard(P0, &id).unwrap()).unwrap());
        assert!(s.find_in_hand(P0, &id).is_some());
        exiled(&s, &CRYSTAL_DRAGON_ROB_THE_HOARD);
    }
    assert!(rob(s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap()).is_err());
    assert!(rob(s.find_in_graveyard(P1, &SOL_RING).unwrap()).is_err());
}

// ----- Cut a Deal -------------------------------------------------------------

/// You draw one for the opponent who drew, even one who drew two, and none
/// if they couldn't draw.
#[test]
fn cut_a_deal_counts_the_opponents_who_drew() {
    let deal = |theirs: &[OracleId], mine: &[OracleId]| {
        let s = plenty(
            Scenario::new()
                .battlefield(P0, mine)
                .battlefield(P1, theirs)
                .unknown_library(P0, 5)
                .unknown_library(P1, 5)
                .hand(P0, &[CUT_A_DEAL]),
            P0,
        )
        .build();
        let s = play(&s, P0, &CUT_A_DEAL, vec![]);
        (s.player(P0).hand.len(), s.player(P1).hand.len())
    };
    assert_eq!(deal(&[], &[]), (1, 1));
    assert_eq!(deal(&[THOUGHT_REFLECTION], &[]), (1, 2));
    let mute = CardDefinition::artifact(OracleId::new("test-mute"), "Mute", "{0}")
        .with_ability(Ability::Static(StaticAbility::cant_draw(Who::Opponent)));
    let s = plenty(
        Scenario::new()
            .permanent(P0, mute)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .hand(P0, &[CUT_A_DEAL]),
        P0,
    )
    .build();
    let s = play(&s, P0, &CUT_A_DEAL, vec![]);
    assert_eq!((s.player(P0).hand.len(), s.player(P1).hand.len()), (0, 0));
}

// ----- Deep Gnome Terramancer -------------------------------------------------

/// Not for a land an opponent plays; once for lands put onto the
/// battlefield together; again the same turn only if you declined.
#[test]
fn deep_gnome_terramancer_follows_unplayed_lands() {
    let ramp = |name: &str| {
        free_instant(
            name,
            vec![],
            Effect::put_onto_battlefield(Objects::Matching(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_type(CardType::Land),
            )),
        )
    };
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[DEEP_GNOME_TERRAMANCER])
        .library(P0, &[PLAINS, PLAINS, FOREST])
        .graveyard(P1, &[ISLAND, ISLAND])
        .graveyard(P0, &[SWAMP])
        .hand(P1, &[MOUNTAIN])
        .card_in_hand(P1, ramp("Ramp"))
        .card_in_hand(P0, ramp("My Ramp"))
        .build();
    let s = play_land(&s, P1, &MOUNTAIN);
    assert!(s.stack.is_empty());
    let yours = play_named(&act(&s, GameAction::pass(P1)), P0, "My Ramp", vec![]);
    bf(&yours, P0, &SWAMP);
    assert!(yours.stack.is_empty());
    let s = play_named(&s, P1, "Ramp", vec![]);
    assert_eq!(s.stack.len(), 1, "once for both");
    let s = resolve_top(&s);
    let declined = option(&s, P0, 0);
    assert!(all_named(&declined, P0, "Plains").is_empty());

    let s = option(&s, P0, 1);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    assert!(cant_choose(&s, P0, vec![forest]));
    let plains = find_in_library(&s, P0, &PLAINS).unwrap();
    let s = choose(&s, P0, vec![plains]);
    let plains = bf(&s, P0, &PLAINS);
    assert!(s.object(plains).unwrap().tapped);
}

/// "Do this only once each turn" is the search, not the trigger: a
/// declined one leaves it for a later land the same turn (rule 603.2h).
#[test]
fn deep_gnome_terramancer_searches_once_a_turn() {
    let ramp = || {
        free_instant(
            "Ramp",
            vec![],
            Effect::create_tokens(
                CardDefinition::land(OracleId::new("test-plot"), "Plot of Land"),
                1,
            ),
        )
    };
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[DEEP_GNOME_TERRAMANCER])
        .library(P0, &[PLAINS, PLAINS, PLAINS])
        .card_in_hand(P1, ramp())
        .card_in_hand(P1, ramp())
        .card_in_hand(P1, ramp())
        .build();
    let s = resolve_top(&play_named(&s, P1, "Ramp", vec![]));
    let s = option(&s, P0, 0);
    let s = resolve_top(&play_named(&s, P1, "Ramp", vec![]));
    let s = option(&s, P0, 1);
    let plains = find_in_library(&s, P0, &PLAINS).unwrap();
    let s = choose(&s, P0, vec![plains]);
    let s = play_named(&s, P1, "Ramp", vec![]);
    assert!(s.stack.is_empty());
    assert_eq!(all_named(&s, P0, "Plains").len(), 1);
}

// ----- Ellyn Harbreeze, Busybody ----------------------------------------------

/// She counts every token you created this turn, one that's gone too, but
/// not an opponent's, nor the token a copy of a creature spell became.
#[test]
fn ellyn_harbreeze_counts_created_tokens() {
    let copy = free_instant(
        "Twin It",
        vec![TargetSpec::spell()],
        Effect::copy_spell(Objects::Target(0)),
    );
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[ELLYN_HARBREEZE_BUSYBODY])
            .library(P0, &[FOREST, ISLAND, SWAMP, MOUNTAIN])
            .hand(P0, &[RAISE_THE_ALARM, GRIZZLY_BEARS])
            .card_in_hand(P0, copy)
            .card_in_hand(P0, vindicate())
            .hand(P1, &[RAISE_THE_ALARM])
            .mana(P1, ManaType::White, 2),
        P0,
    )
    .build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let spell = Target::Object(spell_at(&s, 0));
    let s = settle(&cast_named(&s, P0, "Twin It", vec![spell]).unwrap());
    assert_eq!(all_named(&s, P0, "Grizzly Bears").len(), 2);
    let s = act(&s, GameAction::pass(P0));
    let s = play(&s, P1, &RAISE_THE_ALARM, vec![]);
    let look = |s: &GameState| {
        resolve_top(&use_ability(s, P0, &ELLYN_HARBREEZE_BUSYBODY, "{T}", vec![]).unwrap())
    };
    assert_eq!(look(&s).player(P0).library.len(), 4, "none created");

    let s = play(&s, P0, &RAISE_THE_ALARM, vec![]);
    let soldier = Target::Object(the(&s, P0, "Soldier"));
    let s = play_named(&s, P0, "Vindicate It", vec![soldier]);
    let top = s.player(P0).library.clone();
    let s = look(&s);
    assert!(cant_choose(&s, P0, vec![top[2]]), "only two looked at");
    let s = choose(&s, P0, vec![top[1]]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert_eq!(s.player(P0).library.len(), 3);
    assert_eq!(s.player(P0).library.first(), Some(&top[2]));
}

// ----- Backgrounds ------------------------------------------------------------

/// With no commander, a Background does nothing (rule 903.3).
#[test]
fn backgrounds_do_nothing_without_a_commander() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                GRIZZLY_BEARS,
                FAR_TRAVELER,
                FLAMING_FIST,
                FOLK_HERO,
                INSPIRING_LEADER,
                NOBLE_HERITAGE,
                VETERAN_SOLDIER,
            ],
        )
        .build();
    assert!(s.abilities_of(bf(&s, P0, &GRIZZLY_BEARS)).is_empty());
}

/// Far Traveler: a tapped creature of yours, at your end step, comes back
/// as a new, untapped object.
#[test]
fn far_traveler_blinks_a_tapped_creature() {
    let s = Scenario::new()
        .permanent(P0, with_commanders(&FAR_TRAVELER))
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .battlefield_tapped(P1, &[HILL_GIANT])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = to_end_step(&s);
    assert!(cant_target(&s, P0, bf(&s, P1, &HILL_GIANT)));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    let back = bf(&s, P0, &GRIZZLY_BEARS);
    assert_ne!(back, bears);
    assert!(!s.object(back).unwrap().tapped);
    assert_eq!(pt(&s, back), (2, 2));
}

/// Flaming Fist: the attacker alone gains double strike.
#[test]
fn flaming_fist_gives_attackers_double_strike() {
    let s = Scenario::new()
        .permanent(P0, with_commanders(&FLAMING_FIST))
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = attack(&to_declare_attackers(&s), P0, &[bears], P1);
    let s = resolve_top(&s);
    assert!(s.has_keyword(bears, Keyword::DoubleStrike));
    assert!(!s.has_keyword(bf(&s, P0, &HILL_GIANT), Keyword::DoubleStrike));
}

/// Folk Hero: a spell sharing a creature type with the creature, once each
/// turn.
#[test]
fn folk_hero_draws_for_kin() {
    let bear = |n: &str| {
        CardDefinition::instant(OracleId::new(format!("test-{n}")), n, "{0}")
            .also_type(CardType::Kindred)
            .with_subtypes(&["Bear"])
            .spell(vec![], Effect::gain_life(1))
    };
    let s = plenty(
        Scenario::new()
            .permanent(P0, with_commanders(&FOLK_HERO))
            .battlefield(P0, &[GRIZZLY_BEARS])
            .unknown_library(P0, 5)
            .hand(P0, &[HILL_GIANT])
            .card_in_hand(P0, bear("First"))
            .card_in_hand(P0, bear("Second")),
        P0,
    )
    .build();
    let giant = cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool());
    assert_eq!(giant.stack.len(), 1);
    let s = cast_named(&s, P0, "First", vec![]).unwrap();
    assert_eq!(s.stack.len(), 2);
    let s = settle(&s);
    assert_eq!(s.player(P0).hand.len(), 3);
    let s = cast_named(&s, P0, "Second", vec![]).unwrap();
    assert_eq!(s.stack.len(), 1);
}

/// Inspiring Leader: your creature tokens, once for each commander creature.
#[test]
fn inspiring_leader_boosts_your_tokens() {
    let s = plenty(
        Scenario::new()
            .permanent(P0, with_commanders(&INSPIRING_LEADER))
            .battlefield(P0, &[GRIZZLY_BEARS])
            .hand(P0, &[YOURE_CONFRONTED_BY_ROBBERS]),
        P0,
    )
    .build();
    // Every creature is a commander here: the Bears and each Soldier.
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &YOURE_CONFRONTED_BY_ROBBERS,
        vec![],
        Payment::from_pool(),
        Some(1),
    ));
    let soldiers = all_named(&s, P0, "Soldier");
    assert_eq!(soldiers.len(), 3);
    assert_eq!(pt(&s, soldiers[0]), (1 + 2 * 4, 1 + 2 * 4));
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));
}

/// Noble Heritage: each player may put the counters; an opponent who does
/// can't target you until your next turn.
#[test]
fn noble_heritage_rewards_your_generosity() {
    let s = at_upkeep_of(
        Scenario::new()
            .permanent(P0, with_commanders(&NOBLE_HERITAGE))
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT, MOUNTAIN])
            .hand(P1, &[LIGHTNING_BOLT])
            .card_in_hand(P1, vindicate()),
        P0,
    );
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    let mountain = bf(&s, P1, &MOUNTAIN);
    let bolt = |s: &GameState, target| {
        try_cast(
            s,
            P1,
            &LIGHTNING_BOLT,
            vec![target],
            Payment::tap(&[mountain]),
        )
    };
    let s = resolve_top(&s);
    assert!(cant_choose(&s, P0, vec![giant]));
    let s = choose(&s, P0, vec![bears]);
    assert!(cant_choose(&s, P1, vec![bears]));
    assert_eq!(plus_ones(&s, bears), 0, "all choose first");

    let declined = choose(&s, P1, vec![]);
    assert_eq!(plus_ones(&declined, bears), 2);
    let declined = act(&declined, GameAction::pass(P0));
    assert!(bolt(&declined, Target::Player(P0)).is_ok());

    let s = choose(&s, P1, vec![giant]);
    assert_eq!((plus_ones(&s, bears), plus_ones(&s, giant)), (2, 2));
    let during = act(&s, GameAction::pass(P0));
    assert!(bolt(&during, Target::Player(P0)).is_err());
    // Ruling: your permanents aren't protected.
    assert!(bolt(&during, Target::Object(bears)).is_ok());
    // The protection is yours, whatever becomes of the creature.
    let alone = play_named(&during, P1, "Vindicate It", vec![Target::Object(bears)]);
    let alone = act(&alone, GameAction::pass(P0));
    assert!(alone.object(bears).is_none_or(|o| !o.is_on_battlefield()));
    assert!(bolt(&alone, Target::Player(P0)).is_err());
    assert!(bolt(&alone, Target::Player(P1)).is_ok());
    // Their creatures can attack you, and deal no damage.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = to_damage(&attack(&s, P1, &[giant], P0));
    assert_eq!(s.player(P0).life, 20);
    // Until your next turn.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep
    });
    let s = act(&s, GameAction::pass(P0));
    assert!(bolt(&s, Target::Player(P0)).is_ok());
}

/// You don't gain protection for your own counters, and it triggers as the
/// creature enters too.
#[test]
fn noble_heritage_triggers_on_entering() {
    let s = plenty(
        Scenario::new()
            .permanent(P0, with_commanders(&NOBLE_HERITAGE))
            .hand(P0, &[GRIZZLY_BEARS])
            .hand(P1, &[LIGHTNING_BOLT])
            .mana(P1, ManaType::Red, 1),
        P0,
    )
    .build();
    let s = resolve_top(&play(&s, P0, &GRIZZLY_BEARS, vec![]));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = choose(&s, P0, vec![bears]);
    assert_eq!(pt(&s, bears), (4, 4));
    let s = act(&s, GameAction::pass(P0));
    let bolt = vec![Target::Player(P0)];
    assert!(try_cast(&s, P1, &LIGHTNING_BOLT, bolt, Payment::from_pool()).is_ok());
}

/// Veteran Soldier: a Soldier attacking the same opponent, for an attack on
/// a player, not on a planeswalker.
#[test]
fn veteran_soldier_joins_an_attack_on_a_player() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, with_commanders(&VETERAN_SOLDIER))
        .battlefield(P0, &[GRIZZLY_BEARS])
        .permanent(P1, test_jace())
        .life(P0, 40)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let jace = the(&s, P1, "Test Jace");
    let at_jace = attack_each(&s, P0, &[(bears, AttackTarget::Planeswalker(jace))]);
    assert!(at_jace.stack.is_empty());
    let s = attack(&s, P0, &[bears], P1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.pending.is_none(), "it attacks the player, not Jace");
    let soldier = s.object(the(&s, P0, "Soldier")).unwrap();
    assert!(soldier.tapped);
    assert_eq!(soldier.attacking, Some(AttackTarget::Player(P1)));
    assert!(s.stack.is_empty(), "it never attacked");
}

// ----- Flaming Fist Officer ---------------------------------------------------

#[test]
fn flaming_fist_officer_grows_as_others_leave() {
    let s = Scenario::new()
        .battlefield(P0, &[FLAMING_FIST_OFFICER, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .card_in_hand(P0, vindicate())
        .card_in_hand(P0, vindicate())
        .build();
    let officer = bf(&s, P0, &FLAMING_FIST_OFFICER);
    let theirs = Target::Object(bf(&s, P1, &HILL_GIANT));
    let s = settle(&play_named(&s, P0, "Vindicate It", vec![theirs]));
    assert_eq!(pt(&s, officer), (2, 2));
    let mine = Target::Object(bf(&s, P0, &GRIZZLY_BEARS));
    let s = settle(&play_named(&s, P0, "Vindicate It", vec![mine]));
    assert_eq!(pt(&s, officer), (3, 3));
}

// ----- Githzerai Monk ---------------------------------------------------------

#[test]
fn githzerai_monk_taps_the_other_side() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT, SOL_RING])
            .hand(P0, &[GITHZERAI_MONK]),
        P0,
    )
    .build();
    let s = resolve_top(&play(&s, P0, &GITHZERAI_MONK, vec![]));
    let tapped = |p, id: &OracleId| s.object(bf(&s, p, id)).unwrap().tapped;
    assert!(tapped(P1, &HILL_GIANT));
    assert!(!tapped(P1, &SOL_RING));
    assert!(!tapped(P0, &GRIZZLY_BEARS));
    assert!(!tapped(P0, &GITHZERAI_MONK));
}

// ----- Greatsword of Tyr ------------------------------------------------------

/// Up to one creature of the defending player; the counter comes anyway.
#[test]
fn greatsword_of_tyr_counters_and_taps() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .attached(P0, &GREATSWORD_OF_TYR, P0, &GRIZZLY_BEARS)
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    let s = attack(&s, P0, &[bears], P1);
    assert!(cant_target(&s, P0, bf(&s, P0, &SERRA_ANGEL)));
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    assert_eq!(pt(&none, bears), (3, 3));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert_eq!(pt(&s, bears), (3, 3));
    assert!(s.object(giant).unwrap().tapped);
}

// ----- Guardian Naga ----------------------------------------------------------

/// No damage to it on your turn; on an opponent's turn, as usual.
#[test]
fn guardian_naga_is_safe_on_your_turn() {
    for (active, damage) in [(P0, 0), (P1, 3)] {
        let s = Scenario::new()
            .active_player(active)
            .battlefield(P0, &[GUARDIAN_NAGA_BANISHING_COILS])
            .hand(active, &[LIGHTNING_BOLT])
            .mana(active, ManaType::Red, 1)
            .build();
        let naga = bf(&s, P0, &GUARDIAN_NAGA_BANISHING_COILS);
        let s = play(&s, active, &LIGHTNING_BOLT, vec![Target::Object(naga)]);
        assert_eq!(s.object(naga).unwrap().damage, damage);
    }
}

#[test]
fn banishing_coils_exiles_an_artifact_or_enchantment() {
    let s = plenty(
        Scenario::new()
            .battlefield(P1, &[SOL_RING, HILL_GIANT])
            .hand(P0, &[GUARDIAN_NAGA_BANISHING_COILS]),
        P0,
    )
    .build();
    let card = s.find_in_hand(P0, &GUARDIAN_NAGA_BANISHING_COILS).unwrap();
    let coil = |id| cast_adventure(&s, P0, card, vec![Target::Object(id)], Payment::from_pool());
    assert!(coil(bf(&s, P1, &HILL_GIANT)).is_err());
    let s = resolve_top(&coil(bf(&s, P1, &SOL_RING)).unwrap());
    exiled(&s, &SOL_RING);
    exiled(&s, &GUARDIAN_NAGA_BANISHING_COILS);
}

// ----- Guiding Bolt -----------------------------------------------------------

#[test]
fn guiding_bolt_fells_the_mighty_then_scries() {
    let s = plenty(
        Scenario::new()
            .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT])
            .library(P0, &[FOREST, ISLAND, SWAMP])
            .hand(P0, &[GUIDING_BOLT]),
        P0,
    )
    .build();
    let giant = vec![Target::Object(bf(&s, P1, &HILL_GIANT))];
    assert!(try_cast(&s, P0, &GUIDING_BOLT, giant, Payment::from_pool()).is_err());
    let angel = vec![Target::Object(bf(&s, P1, &SERRA_ANGEL))];
    let s = play(&s, P0, &GUIDING_BOLT, angel);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    let top = s.player(P0).library[..2].to_vec();
    let s = choose(&s, P0, top);
    let swamp = find_in_library(&s, P0, &SWAMP);
    assert_eq!(s.player(P0).library.first().copied(), swamp);
}

// ----- Harper Recruiter -------------------------------------------------------

/// At most one card for each of the four types; one card that is two of them
/// still leaves room for another.
#[test]
fn harper_recruiter_finds_one_of_each() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HARPER_RECRUITER])
        .card_in_library(P0, creature_of("Priest", &["Cleric"], 1, 1))
        .card_in_library(P0, creature_of("Acolyte", &["Cleric"], 1, 1))
        .card_in_library(P0, creature_of("Zealot", &["Cleric", "Rogue"], 1, 1))
        .card_in_library(P0, creature_of("Bear", &["Bear"], 1, 1))
        .card_in_library(P0, creature_of("Mage", &["Wizard"], 1, 1))
        .build();
    let recruiter = bf(&s, P0, &HARPER_RECRUITER);
    let s = resolve_top(&attack(&s, P0, &[recruiter], P1));
    let top = s.player(P0).library.clone();
    assert!(cant_choose(&s, P0, vec![top[0], top[1]]));
    assert!(cant_choose(&s, P0, vec![top[0], top[1], top[2]]));
    assert!(cant_choose(&s, P0, vec![top[3]]));
    assert!(cant_choose(&s, P0, vec![top[4]]), "the fifth card");
    let none = choose(&s, P0, vec![]);
    assert!(none.player(P0).hand.is_empty());
    let s = choose(&s, P0, vec![top[0], top[2]]);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).library.first(), Some(&top[4]));
}

// ----- Horn of Valhalla -------------------------------------------------------

/// Ysgard's Call for X, then the Horn from exile.
#[test]
fn horn_of_valhalla_calls_then_arms_soldiers() {
    let s = plenty(
        Scenario::new().hand(P0, &[HORN_OF_VALHALLA_YSGARDS_CALL]),
        P0,
    )
    .build();
    let card = s.find_in_hand(P0, &HORN_OF_VALHALLA_YSGARDS_CALL).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, card)
            .payment(Payment::from_pool())
            .adventure(true)
            .x(3)
            .build(),
    ));
    let soldiers = all_named(&s, P0, "Soldier");
    assert_eq!(soldiers.len(), 3);
    let card = exiled(&s, &HORN_OF_VALHALLA_YSGARDS_CALL);
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let on = vec![Target::Object(soldiers[0])];
    let s = use_ability(&s, P0, &HORN_OF_VALHALLA_YSGARDS_CALL, "Equip", on).unwrap();
    let s = resolve_top(&s);
    assert_eq!(pt(&s, soldiers[0]), (4, 4));
    assert_eq!(pt(&s, soldiers[1]), (1, 1));
}

// ----- Icewind Stalwart -------------------------------------------------------

/// Up to one non-Warrior of yours; it may be skipped.
#[test]
fn icewind_stalwart_blinks_a_non_warrior() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[ROVING_HARPER])
            .battlefield(P1, &[HILL_GIANT])
            .unknown_library(P0, 3)
            .hand(P0, &[ICEWIND_STALWART]),
        P0,
    )
    .build();
    let s = play(&s, P0, &ICEWIND_STALWART, vec![]);
    assert!(cant_target(&s, P0, bf(&s, P0, &ICEWIND_STALWART)));
    assert!(cant_target(&s, P0, bf(&s, P1, &HILL_GIANT)));
    let skipped = settle(&choose_targets(&s, P0, vec![]));
    assert!(skipped.player(P0).hand.is_empty());
    let harper = Target::Object(bf(&s, P0, &ROVING_HARPER));
    let s = settle(&choose_targets(&s, P0, vec![harper]));
    // Roving Harper's own ability drew a card.
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- Lae'zel's Acrobatics ---------------------------------------------------

/// 1-9: back at the next end step. 10-20: back, away again, and back at the
/// next end step, so it enters twice. Tokens stay.
#[test]
fn laezels_acrobatics_leaves_and_returns() {
    for (natural, now) in [(9, 0), (10, 1)] {
        let s = plenty(
            Scenario::new()
                .battlefield(P0, &[ROVING_HARPER, HILL_GIANT])
                .battlefield(P1, &[GRIZZLY_BEARS])
                .unknown_library(P0, 5)
                .hand(P0, &[RAISE_THE_ALARM, LAEZELS_ACROBATICS]),
            P0,
        )
        .build();
        let s = play(&s, P0, &RAISE_THE_ALARM, vec![]);
        let s = play(&rig(&s, natural), P0, &LAEZELS_ACROBATICS, vec![]);
        // Any triggers wait until it has finished resolving.
        assert_eq!(s.stack.len(), now);
        let s = settle(&s);
        assert_eq!(s.player(P0).hand.len(), now);
        assert_eq!(all_named(&s, P0, "Soldier").len(), 2);
        assert_eq!(exiled_owned_by(&s, P0).len(), 2, "{natural}");
        bf(&s, P1, &GRIZZLY_BEARS);
        let s = settle(&to_end_step(&s));
        bf(&s, P0, &HILL_GIANT);
        bf(&s, P0, &ROVING_HARPER);
        assert_eq!(s.player(P0).hand.len(), now + 1);
        assert!(exiled_owned_by(&s, P0).is_empty());
    }
}

// ----- Lae'zel, Vlaakith's Champion -------------------------------------------

/// One more of each kind on your creatures, your planeswalkers and you; not
/// on an opponent's creature, nor on your artifacts, nor counters an
/// opponent puts.
#[test]
fn laezel_adds_a_counter() {
    let put = |name: &str, kind: CounterKind| {
        free_instant(
            name,
            vec![TargetSpec::permanent()],
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: kind,
                count: Amount::Fixed(2),
            },
        )
    };
    let grow = || put("Grow", CounterKind::PlusOnePlusOne);
    let charge = CounterKind::Named("charge".into());
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[LAEZEL_VLAAKITHS_CHAMPION, GRIZZLY_BEARS, SOL_RING])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[LILIANA_OF_THE_VEIL])
            .card_in_hand(P0, grow())
            .card_in_hand(P0, grow())
            .card_in_hand(P0, put("Charge", charge.clone()))
            .card_in_hand(
                P0,
                free_instant("Power Up", vec![], Effect::energy(PlayerRef::Controller, 2)),
            )
            .card_in_hand(P1, grow()),
        P0,
    )
    .build();
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    let ring = bf(&s, P0, &SOL_RING);
    let s = play_named(&s, P0, "Grow", vec![Target::Object(bears)]);
    assert_eq!(plus_ones(&s, bears), 3);
    let s = play_named(&s, P0, "Grow", vec![Target::Object(giant)]);
    assert_eq!(plus_ones(&s, giant), 2);
    let s = play_named(&s, P0, "Charge", vec![Target::Object(ring)]);
    assert_eq!(s.object(ring).unwrap().counter(&charge), 2);
    let s = play_named(&s, P0, "Power Up", vec![]);
    assert_eq!(s.player(P0).counters.get(&CounterKind::energy()), Some(&3));
    let s = play(&s, P0, &LILIANA_OF_THE_VEIL, vec![]);
    let liliana = bf(&s, P0, &LILIANA_OF_THE_VEIL);
    assert_eq!(s.object(liliana).unwrap().counter(&CounterKind::Loyalty), 4);
    let s = act(&s, GameAction::pass(P0));
    let s = play_named(&s, P1, "Grow", vec![Target::Object(bears)]);
    assert_eq!(plus_ones(&s, bears), 5);
}

// ----- Lulu, Loyal Hollyphant -------------------------------------------------

/// Only if a permanent of yours left this turn; only your tapped creatures.
#[test]
fn lulu_rallies_the_tapped() {
    let scenario = || {
        Scenario::new()
            .battlefield(P0, &[LULU_LOYAL_HOLLYPHANT, HILL_GIANT, SOL_RING])
            .battlefield_tapped(P0, &[GRIZZLY_BEARS])
            .battlefield_tapped(P1, &[SERRA_ANGEL])
            .card_in_hand(P0, vindicate())
    };
    let calm = to_end_step(&scenario().build());
    assert!(calm.stack.is_empty());
    let s = scenario().build();
    let ring = Target::Object(bf(&s, P0, &SOL_RING));
    let s = resolve_top(&to_end_step(&play_named(
        &s,
        P0,
        "Vindicate It",
        vec![ring],
    )));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(plus_ones(&s, bears), 1);
    assert!(!s.object(bears).unwrap().tapped);
    for untouched in [bf(&s, P0, &HILL_GIANT), bf(&s, P0, &LULU_LOYAL_HOLLYPHANT)] {
        assert_eq!(plus_ones(&s, untouched), 0);
    }
    let angel = bf(&s, P1, &SERRA_ANGEL);
    assert!(s.object(angel).unwrap().tapped);
}

// ----- Pegasus Guardian -------------------------------------------------------

/// Rescue the Foal makes a permanent of yours leave, so a Pegasus comes at
/// the end step; ruling: even though the Guardian came after.
#[test]
fn pegasus_guardian_rescues_a_foal() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
            .hand(P0, &[PEGASUS_GUARDIAN_RESCUE_THE_FOAL]),
        P0,
    )
    .build();
    let card = s
        .find_in_hand(P0, &PEGASUS_GUARDIAN_RESCUE_THE_FOAL)
        .unwrap();
    let rescue = |id| cast_adventure(&s, P0, card, vec![Target::Object(id)], Payment::from_pool());
    assert!(rescue(bf(&s, P1, &HILL_GIANT)).is_err());
    let s = resolve_top(&rescue(bf(&s, P0, &GRIZZLY_BEARS)).unwrap());
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));
    let card = exiled(&s, &PEGASUS_GUARDIAN_RESCUE_THE_FOAL);
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&to_end_step(&s));
    let pegasus = the(&s, P0, "Pegasus");
    assert_eq!(pt(&s, pegasus), (1, 1));
    assert!(s.has_keyword(pegasus, Keyword::Flying));
}

// ----- Rasaad yn Bashir -------------------------------------------------------

/// Your creatures deal their toughness; with the initiative it's doubled.
#[test]
fn rasaad_fights_with_toughness() {
    let start = |initiative: bool| {
        let s = Scenario::new()
            .battlefield(P0, &[RASAAD_YN_BASHIR])
            .step(Step::DeclareAttackers);
        let s = if initiative { s.initiative(P0) } else { s };
        let s = s.build();
        let rasaad = bf(&s, P0, &RASAAD_YN_BASHIR);
        (attack(&s, P0, &[rasaad], P1), rasaad)
    };
    let (s, _) = start(false);
    assert!(s.stack.is_empty());
    assert_eq!(to_damage(&s).player(P1).life, 17);
    let (s, rasaad) = start(true);
    let s = resolve_top(&s);
    assert_eq!(pt(&s, rasaad), (0, 6));
    assert_eq!(to_damage(&s).player(P1).life, 14);
}

// ----- Recruitment Drive ------------------------------------------------------

#[test]
fn recruitment_drive_follows_its_table() {
    for (natural, name, n) in [
        (1, "Soldier", 2),
        (9, "Soldier", 2),
        (10, "Knight", 2),
        (19, "Knight", 2),
        (20, "Knight", 3),
    ] {
        let s = plenty(Scenario::new().hand(P0, &[RECRUITMENT_DRIVE]), P0).build();
        let s = play(&rig(&s, natural), P0, &RECRUITMENT_DRIVE, vec![]);
        assert_eq!(all_named(&s, P0, name).len(), n, "{natural}");
        assert_eq!(s.permanents_controlled_by(P0).len(), n);
    }
}

// ----- Rescuer Chwinga --------------------------------------------------------

#[test]
fn rescuer_chwinga_may_return_another_permanent() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[PLAINS, SOL_RING])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[RESCUER_CHWINGA]),
        P0,
    )
    .build();
    let s = resolve_top(&play(&s, P0, &RESCUER_CHWINGA, vec![]));
    assert!(option(&s, P0, 0).player(P0).hand.is_empty());
    let s = option(&s, P0, 1);
    assert!(cant_choose(&s, P0, vec![bf(&s, P0, &RESCUER_CHWINGA)]));
    assert!(cant_choose(&s, P0, vec![bf(&s, P1, &HILL_GIANT)]));
    let s = choose(&s, P0, vec![bf(&s, P0, &PLAINS)]);
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
}

// ----- Scouting Hawk ----------------------------------------------------------

#[test]
fn scouting_hawk_catches_up_on_lands() {
    let enter = |theirs: &[OracleId]| {
        let s = plenty(
            Scenario::new()
                .battlefield(P0, &[FOREST])
                .battlefield(P1, theirs)
                .library(P0, &[ISLAND, PLAINS])
                .hand(P0, &[SCOUTING_HAWK]),
            P0,
        )
        .build();
        play(&s, P0, &SCOUTING_HAWK, vec![])
    };
    assert!(enter(&[FOREST]).stack.is_empty());
    let s = resolve_top(&enter(&[FOREST, FOREST]));
    assert!(cant_choose(
        &s,
        P0,
        vec![find_in_library(&s, P0, &ISLAND).unwrap()]
    ));
    let s = choose(&s, P0, vec![find_in_library(&s, P0, &PLAINS).unwrap()]);
    assert!(s.object(bf(&s, P0, &PLAINS)).unwrap().tapped);
}

// ----- Sculpted Sunburst ------------------------------------------------------

/// The opponent's creature must have equal or lesser power than yours;
/// everything not chosen is exiled.
#[test]
fn sculpted_sunburst_spares_one_each() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[HILL_GIANT, GRIZZLY_BEARS])
            .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT, GRIZZLY_BEARS, SOL_RING])
            .hand(P0, &[SCULPTED_SUNBURST]),
        P0,
    )
    .build();
    let s = play(&s, P0, &SCULPTED_SUNBURST, vec![]);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    assert!(cant_choose(&s, P0, vec![]), "not optional");
    assert!(cant_choose(&s, P0, vec![angel]));
    let s = choose(&s, P0, vec![bf(&s, P0, &HILL_GIANT)]);
    assert!(cant_choose(&s, P1, vec![angel]));
    let s = choose(&s, P1, vec![bf(&s, P1, &HILL_GIANT)]);
    bf(&s, P0, &HILL_GIANT);
    bf(&s, P1, &HILL_GIANT);
    bf(&s, P1, &SOL_RING);
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
    assert_eq!(exiled_owned_by(&s, P1).len(), 2);
}

/// An opponent with nothing small enough chooses nothing; ruling: if you
/// chose nothing, nothing is exiled.
#[test]
fn sculpted_sunburst_with_nothing_to_choose() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[SERRA_ANGEL])
            .hand(P0, &[SCULPTED_SUNBURST]),
        P0,
    )
    .build();
    let mut s = play(&s, P0, &SCULPTED_SUNBURST, vec![]);
    if s.pending.is_some() {
        s = choose(&s, P0, vec![bf(&s, P0, &GRIZZLY_BEARS)]);
    }
    bf(&s, P0, &GRIZZLY_BEARS);
    exiled(&s, &SERRA_ANGEL);

    let s = plenty(
        Scenario::new()
            .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT])
            .hand(P0, &[SCULPTED_SUNBURST]),
        P0,
    )
    .build();
    let s = play(&s, P0, &SCULPTED_SUNBURST, vec![]);
    assert!(s.pending.is_none());
    bf(&s, P1, &SERRA_ANGEL);
    bf(&s, P1, &HILL_GIANT);
}

// ----- Goliath Paladin, Seasoned Dungeoneer -----------------------------------

#[test]
fn goliath_paladin_takes_the_initiative() {
    let s = plenty(Scenario::new().hand(P0, &[GOLIATH_PALADIN]), P0).build();
    let s = resolve_top(&play(&s, P0, &GOLIATH_PALADIN, vec![]));
    assert_eq!(s.initiative, Some(P0));
}

/// Whenever you attack, with anything: an attacking party member gains
/// protection from creatures and explores.
#[test]
fn seasoned_dungeoneer_guides_the_party() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[SEASONED_DUNGEONEER, GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .library(P0, &[SERRA_ANGEL, FOREST])
            .hand(P0, &[SEASONED_DUNGEONEER]),
        P0,
    )
    .build();
    let entered = resolve_top(&play(&s, P0, &SEASONED_DUNGEONEER, vec![]));
    assert_eq!(entered.initiative, Some(P0));

    let guide = bf(&s, P0, &SEASONED_DUNGEONEER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = to_declare_attackers(&s);
    let bears_alone = attack(&s, P0, &[bears], P1);
    assert!(
        bears_alone.stack.is_empty(),
        "no target: the Dungeoneer isn't attacking"
    );
    let s = attack(&s, P0, &[guide, bears], P1);
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        assert!(cant_target(&s, P0, bears));
        choose_targets(&s, P0, vec![Target::Object(guide)])
    } else {
        s
    };
    let s = resolve_top(&s);
    // A nonland card: a +1/+1 counter, and the card kept or put into the
    // graveyard.
    assert_eq!(plus_ones(&s, guide), 1);
    let angel = s.player(P0).library[0];
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
    let s = to_declare_blockers(&s);
    let giant = bf(&s, P1, &HILL_GIANT);
    assert!(try_declare_blocks(&s, P1, &[(giant, guide)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(giant, bears)]).is_ok());
}

// ----- Steadfast Unicorn ------------------------------------------------------

/// Only on your turn.
#[test]
fn steadfast_unicorn_only_on_your_turn() {
    let on_turn_of = |active| {
        let s = plenty(
            Scenario::new()
                .active_player(active)
                .battlefield(P0, &[STEADFAST_UNICORN, GRIZZLY_BEARS]),
            P0,
        )
        .build();
        if active == P0 {
            s
        } else {
            act(&s, GameAction::pass(P1))
        }
    };
    let theirs = on_turn_of(P1);
    assert!(use_ability(&theirs, P0, &STEADFAST_UNICORN, "Creatures", vec![]).is_err());
    let s = on_turn_of(P0);
    let s = resolve_top(&use_ability(&s, P0, &STEADFAST_UNICORN, "Creatures", vec![]).unwrap());
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, bears), (3, 3));
    assert!(s.has_keyword(bears, Keyword::Vigilance));
}

// ----- Stick Together ---------------------------------------------------------

/// Rule 700.8d: up to one creature for each of the four types, one creature
/// filling one place; each player's other creatures are sacrificed.
#[test]
fn stick_together_keeps_a_party() {
    let s = plenty(
        Scenario::new()
            .permanent(P0, creature_of("Priest", &["Cleric"], 1, 1))
            .permanent(P0, creature_of("Acolyte", &["Cleric"], 1, 1))
            .permanent(P0, creature_of("Zealot", &["Cleric", "Rogue"], 1, 1))
            .battlefield(P0, &[GRIZZLY_BEARS, SOL_RING])
            .permanent(P1, creature_of("Mage", &["Wizard"], 1, 1))
            .permanent(P1, creature_of("Guard", &["Warrior"], 1, 1))
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[STICK_TOGETHER]),
        P0,
    )
    .build();
    let s = play(&s, P0, &STICK_TOGETHER, vec![]);
    let [priest, acolyte, zealot] = ["Priest", "Acolyte", "Zealot"].map(|n| the(&s, P0, n));
    assert!(cant_choose(&s, P0, vec![priest, acolyte]));
    assert!(cant_choose(&s, P0, vec![priest, acolyte, zealot]));
    assert!(cant_choose(&s, P0, vec![bf(&s, P0, &GRIZZLY_BEARS)]));
    let s = choose(&s, P0, vec![priest, zealot]);
    assert!(s.object(acolyte).is_some_and(|o| o.is_on_battlefield()));
    // "Up to one": they may leave some out.
    let s = choose(&s, P1, vec![the(&s, P1, "Mage")]);
    let names = |p| {
        let mut names: Vec<String> = s
            .permanents_controlled_by(p)
            .into_iter()
            .map(|id| face_name(&s, id))
            .collect();
        names.sort();
        names
    };
    assert_eq!(names(P0), ["Priest", "Sol Ring", "Zealot"]);
    assert_eq!(names(P1), ["Mage"]);
}

// ----- Stoneskin --------------------------------------------------------------

#[test]
fn stoneskin_hardens_in_response() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[STONESKIN])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 3)
        .mana(P1, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let on = vec![Target::Object(bears)];
    let s = cast(&s, P1, &LIGHTNING_BOLT, on.clone(), Payment::from_pool());
    let s = act(&s, GameAction::pass(P1));
    let s = settle(&cast(&s, P0, &STONESKIN, on, Payment::from_pool()));
    assert_eq!(pt(&s, bears), (2, 12));
    assert_eq!(s.object(bears).unwrap().damage, 3);
}

// ----- Undercellar Sweep ------------------------------------------------------

/// Whoever of you and the player you're attacking has the initiative; not
/// an opponent only whose planeswalker you attack (rule 508.6).
#[test]
fn undercellar_sweep_needs_the_initiative_in_the_fight() {
    let attacked = |holder: Option<PlayerId>, jace: bool| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[UNDERCELLAR_SWEEP, GRIZZLY_BEARS])
            .permanent(P1, test_jace());
        let s = match holder {
            Some(p) => s.initiative(p),
            None => s,
        };
        let s = s.build();
        let target = if jace {
            AttackTarget::Planeswalker(the(&s, P1, "Test Jace"))
        } else {
            AttackTarget::Player(P1)
        };
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        attack_each(&s, P0, &[(bears, target)])
    };
    assert!(attacked(None, false).stack.is_empty());
    assert!(attacked(Some(P1), true).stack.is_empty());
    assert_eq!(attacked(Some(P0), true).stack.len(), 1);
    let s = attacked(Some(P1), false);
    assert_eq!(s.stack.len(), 1);
    // Rule 508.4: what each attacks is yours to choose.
    let s = resolve_top(&s);
    let s = option(&option(&s, P0, 0), P0, 1);
    let attacking: Vec<_> = all_named(&s, P0, "Soldier")
        .into_iter()
        .map(|id| s.object(id).unwrap())
        .map(|o| (o.tapped, o.attacking))
        .collect();
    let jace = the(&s, P1, "Test Jace");
    assert_eq!(attacking.len(), 2);
    assert!(attacking.contains(&(true, Some(AttackTarget::Player(P1)))));
    assert!(attacking.contains(&(true, Some(AttackTarget::Planeswalker(jace)))));
}

// ----- White Plume Adventurer -------------------------------------------------

/// At each opponent's upkeep one creature untaps; all of them once you've
/// completed a dungeon.
#[test]
fn white_plume_adventurer_untaps_at_their_upkeep() {
    let scenario = || {
        Scenario::new().battlefield_tapped(
            P0,
            &[WHITE_PLUME_ADVENTURER, GRIZZLY_BEARS, HILL_GIANT, PLAINS],
        )
    };
    let mine = at_upkeep_of(scenario(), P0);
    assert!(mine.stack.is_empty());
    let s = at_upkeep_of(scenario(), P1);
    let tapped = |s: &GameState| {
        s.permanents_controlled_by(P0)
            .into_iter()
            .filter(|id| s.object(*id).unwrap().tapped)
            .count()
    };
    let one = resolve_top(&s);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let one = choose(&one, P0, vec![bears]);
    assert!(!one.object(bears).unwrap().tapped);
    assert_eq!(tapped(&one), 3);

    let mut s = s;
    s.player_mut(P0).completed_dungeons.push(UNDERCITY);
    assert_eq!(tapped(&resolve_top(&s)), 1, "only the Plains");
}

// ----- Windshaper Planetar ----------------------------------------------------

/// Each attacker's attack may be turned to another player or permanent.
#[test]
fn windshaper_planetar_redirects_attackers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .permanent(P1, test_jace())
        .battlefield(P1, &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
        .hand(P1, &[WINDSHAPER_PLANETAR])
        .build();
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT));
    let jace = the(&s, P1, "Test Jace");
    let plains = all_named(&s, P1, "Plains");
    let s = attack(&s, P0, &[bears, giant], P1);
    let s = act(&s, GameAction::pass(P0));
    let s = cast(&s, P1, &WINDSHAPER_PLANETAR, vec![], Payment::tap(&plains));
    let mut s = resolve_top(&resolve_top(&s));
    let mut asked = vec![];
    while let Some(Decision::EffectChoice {
        player,
        choice: EffectChoice::AttackTarget {
            creatures, options, ..
        },
        ..
    }) = s.pending.clone()
    {
        assert_eq!(player, P1);
        assert!(options.contains(&AttackTarget::Player(P1)));
        let to = if creatures[0] == giant {
            AttackTarget::Planeswalker(jace)
        } else {
            AttackTarget::Player(P1)
        };
        asked.push(creatures[0]);
        let i = options.iter().position(|o| *o == to).unwrap();
        s = option(&s, P1, i);
    }
    asked.sort();
    let mut both = vec![bears, giant];
    both.sort();
    assert_eq!(asked, both);
    let attacking = |id| s.object(id).unwrap().attacking;
    assert_eq!(attacking(giant), Some(AttackTarget::Planeswalker(jace)));
    assert_eq!(attacking(bears), Some(AttackTarget::Player(P1)));
    assert!(s.stack.is_empty());
}

/// Ruling: outside the declare attackers step it doesn't trigger.
#[test]
fn windshaper_planetar_only_while_attackers_are_declared() {
    let (s, _) = cast_creature(&WINDSHAPER_PLANETAR, "{4}{W}");
    assert!(s.stack.is_empty());
    assert!(s.pending.is_none());
}

// ----- You're Confronted by Robbers, Your Temple Is Under Attack --------------

#[test]
fn youre_confronted_by_robbers_stalls() {
    let s = plenty(
        Scenario::new()
            .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
            .hand(P0, &[YOURE_CONFRONTED_BY_ROBBERS]),
        P0,
    )
    .build();
    let (giant, bears) = (bf(&s, P1, &HILL_GIANT), bf(&s, P1, &GRIZZLY_BEARS));
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &YOURE_CONFRONTED_BY_ROBBERS,
        vec![Target::Object(giant), Target::Object(bears)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(s.object(giant).unwrap().tapped && s.object(bears).unwrap().tapped);
}

#[test]
fn your_temple_is_under_attack_protects_or_deals() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .hand(P0, &[YOUR_TEMPLE_IS_UNDER_ATTACK]),
        P0,
    )
    .build();
    let choose_mode = |targets, mode| {
        resolve_top(&cast_mode(
            &s,
            P0,
            &YOUR_TEMPLE_IS_UNDER_ATTACK,
            targets,
            Payment::from_pool(),
            Some(mode),
        ))
    };
    let prayed = choose_mode(vec![], 0);
    let safe = |id| prayed.has_keyword(id, Keyword::Indestructible);
    assert!(safe(bf(&s, P0, &GRIZZLY_BEARS)));
    assert!(!safe(bf(&s, P1, &HILL_GIANT)));
    let dealt = choose_mode(vec![Target::Player(P1)], 1);
    assert_eq!(dealt.player(P0).hand.len(), 2);
    assert_eq!(dealt.player(P1).hand.len(), 2);
}

/// Rule 702.116a: in a two-player game the only opponent is the defending
/// player, so myriad triggers and makes no token.
#[test]
fn myriad_makes_no_token_with_one_opponent() {
    for (card, given) in [
        (WYRMS_CROSSING_PATROL, vec![WYRMS_CROSSING_PATROL]),
        (TABAXI_TOUCANEERS, vec![TABAXI_TOUCANEERS]),
        // Legion Loyalty gives it to your creatures.
        (BEAR_CUB, vec![BEAR_CUB, LEGION_LOYALTY]),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &given)
            .step(Step::DeclareAttackers)
            .build();
        let it = s.find_on_battlefield(P0, &card).unwrap();
        let s = attack(&s, P0, &[it], P1);
        assert_eq!(s.stack.len(), 1, "{card:?}");
        let s = resolve_top(&s);
        assert_eq!(s.battlefield.len(), given.len(), "{card:?}");
        assert!(s.pending.is_none());
    }
    // Only your creatures.
    let s = Scenario::new()
        .battlefield(P0, &[LEGION_LOYALTY])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(s.abilities_of(cub).is_empty());
}

#[test]
fn hammers_of_moradin_taps_up_to_one_creature_of_the_opponents() {
    let s = Scenario::new()
        .battlefield(P0, &[HAMMERS_OF_MORADIN, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .step(Step::DeclareAttackers)
        .build();
    let hammers = s.find_on_battlefield(P0, &HAMMERS_OF_MORADIN).unwrap();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[hammers], P1);
    assert!(cant_target(&s, P0, mine));
    let tapped = settle(&choose_targets(&s, P0, vec![Target::Object(theirs)]));
    assert!(tapped.object(theirs).unwrap().tapped);
    let none = settle(&choose_targets(&s, P0, vec![]));
    assert!(!none.object(theirs).unwrap().tapped);
}

/// Each condition is its own (the card's ruling), and compares the damaged
/// player with each other player as the ability gets to it.
#[test]
fn battle_angels_of_tyr_compare_the_damaged_player_with_the_others() {
    let hit = |scenario: Scenario| {
        let s = scenario
            .battlefield(P0, &[BATTLE_ANGELS_OF_TYR])
            .unknown_library(P0, 3)
            .step(Step::DeclareAttackers)
            .build();
        let angels = s.find_on_battlefield(P0, &BATTLE_ANGELS_OF_TYR).unwrap();
        let s = to_damage(&attack(&s, P0, &[angels], P1));
        settle(&s)
    };
    let got = |s: &GameState| {
        (
            s.player(P0).hand.len(),
            all_named(s, P0, "Treasure").len(),
            s.player(P0).life,
        )
    };
    // Ahead in everything, 20 - 4 life against 10.
    let s = hit(Scenario::new()
        .life(P0, 10)
        .hand(P1, &[FOREST])
        .battlefield(P1, &[FOREST]));
    assert_eq!(got(&s), (1, 1, 13));
    // Level in cards and lands, and behind in life once the damage is dealt.
    let s = hit(Scenario::new()
        .hand(P0, &[FOREST])
        .hand(P1, &[FOREST])
        .battlefield(P0, &[FOREST])
        .battlefield(P1, &[FOREST]));
    assert_eq!(got(&s), (1, 0, 20));
    // Ahead in lands alone.
    let s = hit(Scenario::new().battlefield(P1, &[FOREST]));
    assert_eq!(got(&s), (0, 1, 20));
}

/// Rule 508.5: the defending player is still the one the creature was
/// attacking before it left combat, and the target still legal.
#[test]
fn greatsword_of_tyr_taps_even_when_its_bearer_is_gone() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &GREATSWORD_OF_TYR, P0, &GRIZZLY_BEARS)
        .battlefield(P1, &[HILL_GIANT])
        .card_in_hand(P0, vindicate())
        .build();
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    let s = attack(&s, P0, &[bears], P1);
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    let s = play_named(&s, P0, "Vindicate It", vec![Target::Object(bears)]);
    assert!(s.object(bears).is_none());
    let s = resolve_top(&s);
    assert!(s.object(giant).unwrap().tapped);
}
