//! The Lord of the Rings: Tales of Middle-earth (LTR): black cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

// ----- Helpers ---------------------------------------------------------------------------

/// "{0}: [effect]", an instant.
fn spell(name: &str, targets: Vec<TargetSpec>, effect: Effect) -> CardDefinition {
    let id = format!("ltrb-{}", name.to_lowercase().replace(' ', "-"));
    CardDefinition::instant(OracleId::new(&id), name, "{0}").spell(targets, effect)
}

/// "{0}: Destroy target creature."
fn doom() -> CardDefinition {
    spell(
        "Test Doom",
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    )
}

/// "{0}: The Ring tempts you."
fn tempting() -> CardDefinition {
    spell("Test Tempting", vec![], Effect::ring_tempts_you())
}

/// "{0}: Draw N cards."
fn drawing(n: i32) -> CardDefinition {
    spell("Test Drawing", vec![], Effect::draw(n))
}

/// "{0}: You gain 5 life."
fn healing() -> CardDefinition {
    spell("Test Healing", vec![], Effect::gain_life(5))
}

/// Casts the runtime card of that name from hand and resolves it (not what it
/// triggers).
fn sling(s: &GameState, player: PlayerId, name: &str, targets: Vec<Target>) -> GameState {
    resolve_top(&respond(s, player, name, targets))
}

/// Casts the runtime card of that name from hand, left on the stack.
fn respond(s: &GameState, player: PlayerId, name: &str, targets: Vec<Target>) -> GameState {
    let card = s.find_in_hand_named(player, name).unwrap();
    cast_from(s, player, card, targets, Payment::from_pool()).unwrap()
}

/// Casts the card and resolves everything, up to a decision.
fn run(s: &GameState, player: PlayerId, card: &OracleId, targets: Vec<Target>) -> GameState {
    resolve_stack(&cast(s, player, card, targets, Payment::from_pool()))
}

fn army(s: &GameState, player: PlayerId) -> Option<ObjectId> {
    s.permanents()
        .find(|o| {
            o.controller == player
                && s.characteristics(o.id)
                    .is_some_and(|c| c.has_subtype("Army"))
        })
        .map(|o| o.id)
}

/// Every token on the battlefield.
fn all_tokens(s: &GameState) -> Vec<ObjectId> {
    s.objects_matching(&ObjectFilter::permanent().token(true), P0, None)
}

/// How many tokens with this subtype the player controls.
fn tokens(s: &GameState, player: PlayerId, subtype: &str) -> usize {
    all_tokens(s)
        .into_iter()
        .filter(|id| {
            s.object(*id).unwrap().controller == player
                && s.characteristics(*id).unwrap().has_subtype(subtype)
        })
        .count()
}

/// The token of that name.
fn token_named(s: &GameState, name: &str) -> ObjectId {
    all_tokens(s)
        .into_iter()
        .find(|id| s.characteristics(*id).unwrap().name.starts_with(name))
        .unwrap_or_else(|| panic!("no {name} token"))
}

fn tempted(s: &GameState, player: PlayerId) -> u32 {
    s.player(player).ring_tempted
}

fn bearer(s: &GameState) -> Option<ObjectId> {
    s.objects_matching(&ObjectFilter::permanent().ring_bearer(true), P0, None)
        .first()
        .copied()
}

fn life(s: &GameState, player: PlayerId) -> i32 {
    s.player(player).life
}

fn obj(id: ObjectId) -> Vec<Target> {
    vec![Target::Object(id)]
}

/// Passes to the step, stopping at any priority there.
fn to_step(s: &GameState, step: Step) -> GameState {
    advance_until(s, |s| s.turn.step == step && s.priority.is_some())
}

// ----- Bitter Downfall -------------------------------------------------------------------

/// Bitter Downfall costs {3} less only if its target was dealt damage this
/// turn, and its controller loses 2 life.
#[test]
fn bitter_downfall_costs_less_against_a_damaged_creature() {
    let s = Scenario::new()
        .hand(P0, &[BITTER_DOWNFALL, LIGHTNING_BOLT])
        .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = run(&s, P0, &LIGHTNING_BOLT, obj(angel));
    assert!(try_cast(&s, P0, &BITTER_DOWNFALL, obj(giant), Payment::from_pool()).is_err());
    let s = run(&s, P0, &BITTER_DOWNFALL, obj(angel));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert_eq!(life(&s, P1), 18);
}

// ----- The Black Breath ------------------------------------------------------------------

/// The Black Breath: the opponents' creatures get -1/-1, yours don't, and
/// the Ring tempts you.
#[test]
fn the_black_breath_shrinks_opponents_creatures_and_tempts() {
    let s = Scenario::new()
        .hand(P0, &[THE_BLACK_BREATH])
        .battlefield(P0, &[LLANOWAR_ELVES])
        .battlefield(P1, &[LLANOWAR_ELVES, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    let s = run(&s, P0, &THE_BLACK_BREATH, vec![]);
    assert!(s.find_on_battlefield(P1, &LLANOWAR_ELVES).is_none());
    assert_eq!(pt(&s, bf(&s, P1, &GRIZZLY_BEARS)), (1, 1));
    assert_eq!(pt(&s, elves), (1, 1));
    assert_eq!(bearer(&s), Some(elves));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(pt(&s, bf(&s, P1, &GRIZZLY_BEARS)), (2, 2));
}

// ----- Call of the Ring ------------------------------------------------------------------

/// Call of the Ring: your upkeep tempts you, and choosing a Ring-bearer
/// (even the one it already was) lets you pay 2 life to draw a card.
#[test]
fn call_of_the_ring_pays_life_for_a_card() {
    let s = at_upkeep_of(
        Scenario::new()
            .battlefield(P0, &[CALL_OF_THE_RING, LLANOWAR_ELVES])
            .card_in_hand(P0, tempting()),
        P0,
    );
    let hand = s.player(P0).hand.len();
    let s = resolve_stack(&s);
    assert_eq!(bearer(&s), Some(bf(&s, P0, &LLANOWAR_ELVES)));
    let paid = resolve_stack(&pay(&s, P0, Some(Payment::default())));
    assert_eq!(life(&paid, P0), 18);
    assert_eq!(paid.player(P0).hand.len(), hand + 1);
    let declined = resolve_stack(&pay(&s, P0, None));
    assert_eq!(life(&declined, P0), 20);
    assert_eq!(declined.player(P0).hand.len(), hand);
    // The same creature again still counts as choosing it.
    let again = resolve_stack(&sling(&declined, P0, "Test Tempting", vec![]));
    let again = pay(&again, P0, Some(Payment::default()));
    assert_eq!(life(&again, P0), 18);
}

/// Call of the Ring: with no creature to choose, only the tempting happens.
#[test]
fn call_of_the_ring_needs_a_creature_chosen() {
    let s = at_upkeep_of(Scenario::new().battlefield(P0, &[CALL_OF_THE_RING]), P0);
    let s = resolve_top(&s);
    assert_eq!(tempted(&s, P0), 1);
    assert!(s.stack.is_empty() && s.pending.is_none());
}

/// Call of the Ring doesn't trigger in an opponent's upkeep.
#[test]
fn call_of_the_ring_only_your_upkeep() {
    let s = at_upkeep_of(Scenario::new().battlefield(P0, &[CALL_OF_THE_RING]), P1);
    assert!(s.stack.is_empty());
}

// ----- Cirith Ungol Patrol ---------------------------------------------------------------

/// Cirith Ungol Patrol sacrifices another creature, never itself, to draw a
/// card and make a Food.
#[test]
fn cirith_ungol_patrol_draws_and_cooks() {
    let s = Scenario::new()
        .battlefield(P0, &[CIRITH_UNGOL_PATROL, LLANOWAR_ELVES])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Black, 1)
        .build();
    let patrol = bf(&s, P0, &CIRITH_UNGOL_PATROL);
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    let i = ability_index(&s, patrol, "Sacrifice another");
    assert!(activate(&s, P0, patrol, i, vec![], sacrificing(patrol)).is_err());
    let s = resolve_stack(&activate(&s, P0, patrol, i, vec![], sacrificing(elves)).unwrap());
    assert!(s.object(patrol).unwrap().tapped);
    assert!(s.find_in_graveyard(P0, &LLANOWAR_ELVES).is_some());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(tokens(&s, P0, "Food"), 1);
}

// ----- Claim the Precious ----------------------------------------------------------------

/// Claim the Precious destroys its target and tempts you, even with no
/// creature; without a legal target it does neither.
#[test]
fn claim_the_precious_destroys_and_tempts() {
    let s = Scenario::new()
        .hand(P0, &[CLAIM_THE_PRECIOUS])
        .card_in_hand(P0, doom())
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 3)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let claimed = cast(
        &s,
        P0,
        &CLAIM_THE_PRECIOUS,
        obj(giant),
        Payment::from_pool(),
    );
    let s = resolve_stack(&claimed);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(tempted(&s, P0), 1);
    let s = resolve_stack(&respond(&claimed, P0, "Test Doom", obj(giant)));
    assert_eq!(tempted(&s, P0), 0);
}

// ----- Dunland Crebain, Easterling Vanguard ----------------------------------------------

/// Dunland Crebain flies and amasses Orcs 2 as it enters: a black Orc Army.
#[test]
fn dunland_crebain_amasses_two() {
    let (s, crebain) = cast_creature(&DUNLAND_CREBAIN, "{2}{B}");
    assert!(s.has_keyword(crebain, Keyword::Flying));
    let army = army(&s, P0).unwrap();
    assert_eq!(pt(&s, army), (2, 2));
    let c = s.characteristics(army).unwrap();
    assert!(c.has_subtype("Orc"));
    assert_eq!(c.colors, vec![mana::Color::Black]);
}

/// Easterling Vanguard amasses Orcs 1 as it dies; the Army you have grows.
#[test]
fn easterling_vanguard_amasses_as_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[EASTERLING_VANGUARD, EASTERLING_VANGUARD])
        .card_in_hand(P0, doom())
        .card_in_hand(P0, doom())
        .build();
    let v = s.find_all_on_battlefield(P0, &EASTERLING_VANGUARD);
    let s = resolve_stack(&sling(&s, P0, "Test Doom", obj(v[0])));
    assert_eq!(pt(&s, army(&s, P0).unwrap()), (1, 1));
    let s = resolve_stack(&sling(&s, P0, "Test Doom", obj(v[1])));
    assert_eq!(pt(&s, army(&s, P0).unwrap()), (2, 2));
    assert_eq!(tokens(&s, P0, "Army"), 1);
}

// ----- Gollum, Patient Plotter -----------------------------------------------------------

/// Gollum tempts you as he leaves the battlefield, not only by dying.
#[test]
fn gollum_patient_plotter_tempts_as_he_leaves() {
    let banish = spell(
        "Test Banish",
        vec![TargetSpec::creature()],
        Effect::exile(Objects::Target(0)),
    );
    let s = Scenario::new()
        .battlefield(P0, &[GOLLUM_PATIENT_PLOTTER, LLANOWAR_ELVES])
        .card_in_hand(P0, banish)
        .card_in_hand(P0, doom())
        .build();
    let gollum = bf(&s, P0, &GOLLUM_PATIENT_PLOTTER);
    for name in ["Test Banish", "Test Doom"] {
        let s = resolve_stack(&sling(&s, P0, name, obj(gollum)));
        assert_eq!(tempted(&s, P0), 1);
        assert_eq!(bearer(&s), Some(bf(&s, P0, &LLANOWAR_ELVES)));
    }
}

/// Gollum returns from the graveyard for {B} and a sacrificed creature, as a
/// sorcery only.
#[test]
fn gollum_patient_plotter_returns_to_hand() {
    let s = Scenario::new()
        .graveyard(P0, &[GOLLUM_PATIENT_PLOTTER])
        .battlefield(P0, &[LLANOWAR_ELVES])
        .card_in_hand(P0, healing())
        .mana(P0, ManaType::Black, 1)
        .build();
    let gollum = s.find_in_graveyard(P0, &GOLLUM_PATIENT_PLOTTER).unwrap();
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    let i = ability_index(&s, gollum, "Return this card");
    assert!(activate(&s, P0, gollum, i, vec![], Payment::from_pool()).is_err());
    let busy = respond(&s, P0, "Test Healing", vec![]);
    assert!(activate(&busy, P0, gollum, i, vec![], sacrificing(elves)).is_err());
    let s = resolve_stack(&activate(&s, P0, gollum, i, vec![], sacrificing(elves)).unwrap());
    assert!(s.find_in_hand(P0, &GOLLUM_PATIENT_PLOTTER).is_some());
    assert!(s.find_in_graveyard(P0, &LLANOWAR_ELVES).is_some());
}

// ----- Gollum's Bite ---------------------------------------------------------------------

/// Gollum's Bite: -2/-2, then, exiled from the graveyard as a sorcery, the
/// Ring tempts you.
#[test]
fn gollums_bite_shrinks_then_tempts_from_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[GOLLUMS_BITE])
        .card_in_hand(P0, healing())
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 5)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = run(&s, P0, &GOLLUMS_BITE, obj(giant));
    assert_eq!(pt(&s, giant), (1, 1));
    assert_eq!(tempted(&s, P0), 0);
    let bite = s.find_in_graveyard(P0, &GOLLUMS_BITE).unwrap();
    let i = ability_index(&s, bite, "The Ring tempts you");
    let busy = respond(&s, P0, "Test Healing", vec![]);
    assert!(activate(&busy, P0, bite, i, vec![], Payment::from_pool()).is_err());
    let s = resolve_stack(&activate(&s, P0, bite, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(tempted(&s, P0), 1);
    exiled(&s, &GOLLUMS_BITE);
}

// ----- Gorbag of Minas Morgul ------------------------------------------------------------

/// Gorbag: a Goblin that dealt combat damage to a player may be sacrificed;
/// only then does the modal ability trigger. Another creature isn't offered.
#[test]
fn gorbag_of_minas_morgul_trades_a_goblin_for_a_mode() {
    let s = Scenario::new()
        .battlefield(P0, &[GORBAG_OF_MINAS_MORGUL, GOBLIN_PIKER, GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .build();
    let piker = bf(&s, P0, &GOBLIN_PIKER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = attack(&at_declare_attackers(&s), P0, &[piker, bears], P1);
    let s = to_step(&s, Step::CombatDamage);
    assert_eq!(s.stack.len(), 1, "the Goblin, not the Bear");
    let asked = resolve_top(&s);
    let declined = choose(&asked, P0, vec![]);
    assert!(declined.stack.is_empty() && declined.pending.is_none());
    assert!(declined.object(piker).is_some());
    let given = choose(&asked, P0, vec![piker]);
    assert!(given.find_in_graveyard(P0, &GOBLIN_PIKER).is_some());
    assert!(
        matches!(given.pending, Some(Decision::TriggerMode { .. })),
        "{:?}",
        given.pending
    );
    let drew = option(&given, P0, 0);
    assert_eq!(drew.stack.len(), 1, "players may respond");
    assert_eq!(resolve_top(&drew).player(P0).hand.len(), 1);
    let treasure = resolve_top(&option(&given, P0, 1));
    assert_eq!(tokens(&treasure, P0, "Treasure"), 1);
    assert_eq!(treasure.player(P0).hand.len(), 0);
}

/// Gorbag: a creature that died before the ability resolved can't be
/// sacrificed, so nothing more happens.
#[test]
fn gorbag_of_minas_morgul_needs_the_creature_still_there() {
    let s = Scenario::new()
        .battlefield(P0, &[GORBAG_OF_MINAS_MORGUL, GOBLIN_PIKER])
        .card_in_hand(P0, doom())
        .unknown_library(P0, 3)
        .build();
    let piker = bf(&s, P0, &GOBLIN_PIKER);
    let s = attack(&at_declare_attackers(&s), P0, &[piker], P1);
    let s = to_step(&s, Step::CombatDamage);
    let s = resolve_stack(&respond(&s, P0, "Test Doom", obj(piker)));
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).hand.len(), 0);
    assert_eq!(tokens(&s, P0, "Treasure"), 0);
}

// ----- Gothmog, Morgul Lieutenant --------------------------------------------------------

/// Gothmog amasses Orcs 1, and only your creature tokens have deathtouch.
#[test]
fn gothmog_morgul_lieutenant_gives_tokens_deathtouch() {
    let (s, gothmog) = cast_creature(&GOTHMOG_MORGUL_LIEUTENANT, "{3}{B}");
    let army = army(&s, P0).unwrap();
    assert_eq!(pt(&s, army), (1, 1));
    assert!(s.has_keyword(army, Keyword::Deathtouch));
    assert!(!s.has_keyword(gothmog, Keyword::Deathtouch));
}

// ----- Gríma Wormtongue ------------------------------------------------------------------

/// Gríma: opponents can't gain life, you can.
#[test]
fn grima_wormtongue_stops_opponents_gaining_life() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIMA_WORMTONGUE])
        .card_in_hand(P0, healing())
        .card_in_hand(P1, healing())
        .build();
    let s = sling(&s, P0, "Test Healing", vec![]);
    let s = act(&s, GameAction::pass(P0));
    let s = sling(&s, P1, "Test Healing", vec![]);
    assert_eq!((life(&s, P0), life(&s, P1)), (25, 20));
}

/// Gríma: sacrificing another creature costs target player 1 life, and
/// amasses Orcs 2 only if it was legendary.
#[test]
fn grima_wormtongue_amasses_for_a_legendary_sacrifice() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[GRIMA_WORMTONGUE, GOTHMOG_MORGUL_LIEUTENANT, LLANOWAR_ELVES],
        )
        .build();
    let grima = bf(&s, P0, &GRIMA_WORMTONGUE);
    let i = ability_index(&s, grima, "Sacrifice another");
    let at = |victim| {
        activate(
            &s,
            P0,
            grima,
            i,
            vec![Target::Player(P1)],
            sacrificing(victim),
        )
        .map(|s| resolve_stack(&s))
    };
    assert!(at(grima).is_err());
    let legend = at(bf(&s, P0, &GOTHMOG_MORGUL_LIEUTENANT)).unwrap();
    assert_eq!(life(&legend, P1), 19);
    assert_eq!(pt(&legend, army(&legend, P0).unwrap()), (2, 2));
    let elf = at(bf(&s, P0, &LLANOWAR_ELVES)).unwrap();
    assert_eq!(life(&elf, P1), 19);
    assert!(army(&elf, P0).is_none());
}

/// Gríma: a Ring-bearer was legendary as it last existed on the battlefield,
/// whatever its card is in the graveyard.
#[test]
fn grima_wormtongue_counts_a_legendary_ring_bearer() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIMA_WORMTONGUE, LLANOWAR_ELVES])
        .card_in_hand(P0, tempting())
        .build();
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    let s = choose(&sling(&s, P0, "Test Tempting", vec![]), P0, vec![elves]);
    let grima = bf(&s, P0, &GRIMA_WORMTONGUE);
    let i = ability_index(&s, grima, "Sacrifice another");
    let s = activate(
        &s,
        P0,
        grima,
        i,
        vec![Target::Player(P1)],
        sacrificing(elves),
    )
    .unwrap();
    assert_eq!(tokens(&resolve_stack(&s), P0, "Army"), 1);
}

// ----- Grond, the Gatebreaker ------------------------------------------------------------

/// Grond is a creature on your turn while you control an Army, and a Vehicle
/// otherwise.
#[test]
fn grond_the_gatebreaker_is_a_creature_with_an_army_on_your_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[GROND_THE_GATEBREAKER, LLANOWAR_ELVES])
        .hand(P0, &[DUNLAND_CREBAIN])
        .mana(P0, ManaType::Black, 3)
        .unknown_library(P1, 3)
        .build();
    let grond = bf(&s, P0, &GROND_THE_GATEBREAKER);
    let creature = |s: &GameState| {
        s.characteristics(grond)
            .unwrap()
            .types
            .contains(&CardType::Creature)
    };
    assert!(!creature(&s));
    let s = run(&s, P0, &DUNLAND_CREBAIN, vec![]);
    assert!(creature(&s));
    assert_eq!(pt(&s, grond), (5, 5));
    assert!(s.has_keyword(grond, Keyword::Trample));
    let c = s.characteristics(grond).unwrap();
    assert!(c.types.contains(&CardType::Artifact) && c.has_subtype("Vehicle"));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(!creature(&s));
}

/// Grond's crew 3: any creatures with total power 3 make it a creature.
#[test]
fn grond_the_gatebreaker_is_crewed() {
    let s = Scenario::new()
        .battlefield(P0, &[GROND_THE_GATEBREAKER, HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let grond = bf(&s, P0, &GROND_THE_GATEBREAKER);
    let i = s
        .abilities_of(grond)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.costs.contains(&Cost::Crew(3))))
        .unwrap();
    let crew = |who: ObjectId| activate(&s, P0, grond, i, vec![], tapping(&[who]));
    assert!(crew(bf(&s, P0, &GRIZZLY_BEARS)).is_err());
    let s = resolve_stack(&crew(bf(&s, P0, &HILL_GIANT)).unwrap());
    assert_eq!(pt(&s, grond), (5, 5));
    assert!(
        s.characteristics(grond)
            .unwrap()
            .types
            .contains(&CardType::Creature)
    );
}

// ----- Haunt of the Dead Marshes ---------------------------------------------------------

/// Haunt of the Dead Marshes scries as it enters.
#[test]
fn haunt_of_the_dead_marshes_scries() {
    let s = Scenario::new()
        .hand(P0, &[HAUNT_OF_THE_DEAD_MARSHES])
        .library(P0, &[FOREST, SWAMP])
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = run(&s, P0, &HAUNT_OF_THE_DEAD_MARSHES, vec![]);
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert_eq!(
        find_in_library(&s, P0, &SWAMP),
        Some(s.player(P0).library[0])
    );
}

/// Haunt of the Dead Marshes returns tapped, only with a legendary creature.
#[test]
fn haunt_of_the_dead_marshes_returns_beside_a_legend() {
    let at = |friend: OracleId| {
        let s = Scenario::new()
            .graveyard(P0, &[HAUNT_OF_THE_DEAD_MARSHES])
            .battlefield(P0, &[friend])
            .unknown_library(P0, 3)
            .mana(P0, ManaType::Black, 3)
            .build();
        let haunt = s.find_in_graveyard(P0, &HAUNT_OF_THE_DEAD_MARSHES).unwrap();
        let i = ability_index(&s, haunt, "Return this card");
        activate(&s, P0, haunt, i, vec![], Payment::from_pool())
    };
    assert!(at(LLANOWAR_ELVES).is_err());
    let s = resolve_top(&at(GOLLUM_PATIENT_PLOTTER).unwrap());
    let haunt = bf(&s, P0, &HAUNT_OF_THE_DEAD_MARSHES);
    assert!(s.object(haunt).unwrap().tapped);
}

// ----- Isildur's Fateful Strike ----------------------------------------------------------

/// Isildur's Fateful Strike needs a legendary creature or planeswalker; the
/// creature's controller exiles cards of their choice down to four.
#[test]
fn isildurs_fateful_strike_exiles_down_to_four_cards() {
    let s = Scenario::new()
        .hand(P0, &[ISILDURS_FATEFUL_STRIKE])
        .battlefield(P0, &[GOLLUM_PATIENT_PLOTTER])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_hand(P1, 6)
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = run(
        &s,
        P0,
        &ISILDURS_FATEFUL_STRIKE,
        obj(bf(&s, P1, &HILL_GIANT)),
    );
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    let picks = s.player(P1).hand[..2].to_vec();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P1,
                objects: vec![picks[0]]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "exactly the difference"
    );
    let s = choose(&s, P1, picks);
    assert_eq!(s.player(P1).hand.len(), 4);
    assert_eq!(exiled_owned_by(&s, P1).len(), 2);
}

/// Isildur's Fateful Strike: four cards in hand is no difference, and
/// without a legendary creature or planeswalker it can't be cast.
#[test]
fn isildurs_fateful_strike_at_four_cards_and_without_a_legend() {
    let at = |friend: OracleId| {
        let s = Scenario::new()
            .hand(P0, &[ISILDURS_FATEFUL_STRIKE])
            .battlefield(P0, &[friend])
            .battlefield(P1, &[HILL_GIANT])
            .unknown_hand(P1, 4)
            .mana(P0, ManaType::Black, 4)
            .build();
        let giant = bf(&s, P1, &HILL_GIANT);
        try_cast(
            &s,
            P0,
            &ISILDURS_FATEFUL_STRIKE,
            obj(giant),
            Payment::from_pool(),
        )
    };
    assert!(at(LLANOWAR_ELVES).is_err());
    let s = resolve_stack(&at(GOLLUM_PATIENT_PLOTTER).unwrap());
    assert!(s.pending.is_none());
    assert_eq!(s.player(P1).hand.len(), 4);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

// ----- Lash of the Balrog ----------------------------------------------------------------

/// Lash of the Balrog: a sacrificed creature or {4} more.
#[test]
fn lash_of_the_balrog_needs_a_creature_or_four_mana() {
    let at = |black: u32, payment: &dyn Fn(ObjectId) -> Payment| {
        let s = Scenario::new()
            .hand(P0, &[LASH_OF_THE_BALROG])
            .battlefield(P0, &[LLANOWAR_ELVES])
            .battlefield(P1, &[HILL_GIANT])
            .mana(P0, ManaType::Black, black)
            .build();
        let elves = bf(&s, P0, &LLANOWAR_ELVES);
        let giant = bf(&s, P1, &HILL_GIANT);
        try_cast(&s, P0, &LASH_OF_THE_BALROG, obj(giant), payment(elves)).map(|s| resolve_stack(&s))
    };
    assert!(at(1, &|_| Payment::from_pool()).is_err());
    let sacrificed = at(1, &sacrificing).unwrap();
    assert!(sacrificed.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(sacrificed.find_in_graveyard(P0, &LLANOWAR_ELVES).is_some());
    let paid = at(5, &|_| Payment::from_pool()).unwrap();
    assert!(paid.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(paid.find_on_battlefield(P0, &LLANOWAR_ELVES).is_some());
}

// ----- Lobelia Sackville-Baggins ---------------------------------------------------------

/// Lobelia exiles an opponent's creature card that died this turn and makes
/// Treasures equal to its power; older cards and your own aren't targets.
#[test]
fn lobelia_sackville_baggins_robs_the_dead() {
    let s = Scenario::new()
        .hand(P0, &[LOBELIA_SACKVILLE_BAGGINS])
        .card_in_hand(P0, doom())
        .card_in_hand(P0, doom())
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .graveyard(P1, &[SERRA_ANGEL])
        .graveyard_this_turn(P1, &[LLANOWAR_ELVES])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = sling(&s, P0, "Test Doom", obj(bf(&s, P1, &HILL_GIANT)));
    let s = sling(&s, P0, "Test Doom", obj(bf(&s, P0, &GRIZZLY_BEARS)));
    let s = run(&s, P0, &LOBELIA_SACKVILLE_BAGGINS, vec![]);
    let giant = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    for wrong in [
        s.find_in_graveyard(P1, &SERRA_ANGEL).unwrap(),
        s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap(),
    ] {
        let action = GameAction::ChooseTargets {
            player: P0,
            targets: obj(wrong),
        };
        assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
    }
    let s = resolve_stack(&choose_targets(&s, P0, obj(giant)));
    exiled(&s, &HILL_GIANT);
    assert_eq!(tokens(&s, P0, "Treasure"), 3);
    let lobelia = bf(&s, P0, &LOBELIA_SACKVILLE_BAGGINS);
    assert!(s.has_keyword(lobelia, Keyword::Menace));
}

/// Lobelia, by ruling: the power the card last had in the graveyard, where
/// it counted itself, and not the one it has in exile.
#[test]
fn lobelia_sackville_baggins_uses_the_power_it_had_in_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[LOBELIA_SACKVILLE_BAGGINS])
        .card_in_hand(P0, doom())
        .battlefield(P1, &[TARMOGOYF])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = sling(&s, P0, "Test Doom", obj(bf(&s, P1, &TARMOGOYF)));
    let s = run(&s, P0, &LOBELIA_SACKVILLE_BAGGINS, vec![]);
    let s = match s.pending {
        Some(_) => {
            let card = s.find_in_graveyard(P1, &TARMOGOYF).unwrap();
            resolve_stack(&choose_targets(&s, P0, obj(card)))
        }
        None => s,
    };
    exiled(&s, &TARMOGOYF);
    // An instant and a creature; without itself, one card type.
    assert_eq!(tokens(&s, P0, "Treasure"), 2);
}

// ----- March from the Black Gate ---------------------------------------------------------

/// March from the Black Gate amasses as it enters and once for each Army you
/// attack with.
#[test]
fn march_from_the_black_gate_amasses_on_entering_and_attacking() {
    let s = Scenario::new()
        .hand(P0, &[MARCH_FROM_THE_BLACK_GATE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 2)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = run(&s, P0, &MARCH_FROM_THE_BLACK_GATE, vec![]);
    let army = army(&s, P0).unwrap();
    assert_eq!(pt(&s, army), (1, 1));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    let s = advance_until(&s, |s| s.turn.active_player == P0);
    let s = attack(
        &at_declare_attackers(&s),
        P0,
        &[army, bf(&s, P0, &GRIZZLY_BEARS)],
        P1,
    );
    assert_eq!(s.stack.len(), 1);
    assert_eq!(pt(&resolve_stack(&s), army), (2, 2));
}

// ----- Mirkwood Bats ---------------------------------------------------------------------

/// Mirkwood Bats: each token you create and each you sacrifice costs each
/// opponent 1 life; an opponent's tokens and a sacrificed card don't.
#[test]
fn mirkwood_bats_drain_for_tokens_made_and_sacrificed() {
    let treasures = |n| {
        spell(
            "Test Treasures",
            vec![],
            Effect::create_tokens(CardDefinition::artifact_token("Treasure", &["Treasure"]), n),
        )
    };
    let s = Scenario::new()
        .battlefield(P0, &[MIRKWOOD_BATS, CIRITH_UNGOL_PATROL, LLANOWAR_ELVES])
        .card_in_hand(P0, treasures(2))
        .card_in_hand(
            P0,
            spell(
                "Test Loss",
                vec![TargetSpec::object(ObjectFilter::permanent())],
                Effect::sacrifice(Objects::Target(0)),
            ),
        )
        .card_in_hand(P1, treasures(1))
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Black, 1)
        .build();
    let made = sling(&s, P0, "Test Treasures", vec![]);
    assert_eq!(made.stack.len(), 2, "one for each token");
    let made = resolve_stack(&made);
    assert_eq!((life(&made, P0), life(&made, P1)), (20, 18));
    // Sacrificing one.
    let used = sling(&made, P0, "Test Loss", obj(all_tokens(&made)[0]));
    assert_eq!(life(&resolve_stack(&used), P1), 17);
    // An opponent's.
    let theirs = act(&s, GameAction::pass(P0));
    let theirs = resolve_stack(&sling(&theirs, P1, "Test Treasures", vec![]));
    assert_eq!((life(&theirs, P0), life(&theirs, P1)), (20, 20));
    // A sacrificed card; the Food made counts.
    let patrol = bf(&s, P0, &CIRITH_UNGOL_PATROL);
    let i = ability_index(&s, patrol, "Sacrifice another");
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    let s = activate(&s, P0, patrol, i, vec![], sacrificing(elves)).unwrap();
    assert_eq!(s.stack.len(), 1);
    assert_eq!(life(&resolve_stack(&s), P1), 19);
}

// ----- Mordor Muster ---------------------------------------------------------------------

/// Mordor Muster: draw a card, lose 1 life, amass Orcs 1.
#[test]
fn mordor_muster_draws_and_amasses() {
    let s = Scenario::new()
        .hand(P0, &[MORDOR_MUSTER])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = run(&s, P0, &MORDOR_MUSTER, vec![]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(life(&s, P0), 19);
    assert_eq!(pt(&s, army(&s, P0).unwrap()), (1, 1));
}

// ----- Mordor Trebuchet ------------------------------------------------------------------

/// Mordor Trebuchet: attacking with Goblins and Orcs makes one attacking
/// Ballistic Boulder, sacrificed at end of combat; other creatures don't.
#[test]
fn mordor_trebuchet_flings_a_boulder() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                MORDOR_TREBUCHET,
                GOBLIN_PIKER,
                CIRITH_UNGOL_PATROL,
                GRIZZLY_BEARS,
            ],
        )
        .build();
    let [trebuchet, piker, patrol, bears] = [
        MORDOR_TREBUCHET,
        GOBLIN_PIKER,
        CIRITH_UNGOL_PATROL,
        GRIZZLY_BEARS,
    ]
    .map(|c| bf(&s, P0, &c));
    assert!(s.has_keyword(trebuchet, Keyword::Defender));
    let ready = at_declare_attackers(&s);
    assert!(attack(&ready, P0, &[bears], P1).stack.is_empty());
    let s = attack(&ready, P0, &[piker, patrol], P1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_stack(&s);
    let boulder = token_named(&s, "Ballistic Boulder");
    assert!(s.object(boulder).unwrap().tapped);
    assert_eq!(pt(&s, boulder), (2, 1));
    assert!(s.has_keyword(boulder, Keyword::Flying));
    let s = to_step(&s, Step::EndOfCombat);
    assert_eq!(life(&s, P1), 20 - 2 - 4 - 2);
    let s = resolve_stack(&s);
    assert!(s.object(boulder).is_none());
    assert_eq!(s.turn.step, Step::EndOfCombat);
}

// ----- Morgul-Knife Wound ----------------------------------------------------------------

/// Morgul-Knife Wound: -3/-0, and at the creature's controller's upkeep that
/// player pays 2 life or the creature is exiled.
#[test]
fn morgul_knife_wound_exiles_unless_life_is_paid() {
    let s = at_upkeep_of(
        Scenario::new().battlefield(P1, &[HILL_GIANT]).attached(
            P0,
            &MORGUL_KNIFE_WOUND,
            P1,
            &HILL_GIANT,
        ),
        P1,
    );
    assert_eq!(pt(&s, bf(&s, P1, &HILL_GIANT)), (0, 3));
    let s = resolve_top(&s);
    let paid = pay(&s, P1, Some(Payment::default()));
    assert_eq!(life(&paid, P1), 18);
    assert!(paid.find_on_battlefield(P1, &HILL_GIANT).is_some());
    let declined = resolve_stack(&pay(&s, P1, None));
    assert_eq!(life(&declined, P1), 20);
    exiled(&declined, &HILL_GIANT);
    assert!(
        declined
            .find_in_graveyard(P0, &MORGUL_KNIFE_WOUND)
            .is_some()
    );
}

/// Morgul-Knife Wound: a creature that died in response stays in the
/// graveyard (rule 400.7).
#[test]
fn morgul_knife_wound_leaves_a_dead_creature_in_the_graveyard() {
    let s = at_upkeep_of(
        Scenario::new()
            .battlefield(P1, &[HILL_GIANT])
            .card_in_hand(P1, doom())
            .attached(P0, &MORGUL_KNIFE_WOUND, P1, &HILL_GIANT),
        P1,
    );
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_stack(&respond(&s, P1, "Test Doom", obj(giant)));
    let s = match s.pending {
        Some(_) => resolve_stack(&pay(&s, P1, None)),
        None => s,
    };
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

// ----- Nasty End -------------------------------------------------------------------------

/// Nasty End draws two cards, or three instead if the sacrificed creature
/// was legendary, a Ring-bearer included (as it last existed, 608.2h).
#[test]
fn nasty_end_draws_more_for_a_legend() {
    let s = Scenario::new()
        .hand(P0, &[NASTY_END])
        .card_in_hand(P0, tempting())
        .battlefield(P0, &[LLANOWAR_ELVES, GOTHMOG_MORGUL_LIEUTENANT])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Black, 2)
        .build();
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    let gothmog = bf(&s, P0, &GOTHMOG_MORGUL_LIEUTENANT);
    assert!(try_cast(&s, P0, &NASTY_END, vec![], Payment::from_pool()).is_err());
    let drawn = |s: &GameState, victim| {
        let before = s.player(P0).library.len();
        let s = resolve_stack(&cast(s, P0, &NASTY_END, vec![], sacrificing(victim)));
        before - s.player(P0).library.len()
    };
    assert_eq!(drawn(&s, elves), 2);
    assert_eq!(drawn(&s, gothmog), 3);
    let s = choose(&sling(&s, P0, "Test Tempting", vec![]), P0, vec![elves]);
    assert_eq!(drawn(&s, elves), 3);
}

// ----- Nazgûl ----------------------------------------------------------------------------

/// Nazgûl tempts you as it enters, and each of yours then puts a counter on
/// each Wraith you control, chosen or not.
#[test]
fn nazgul_grow_as_the_ring_tempts_you() {
    let s = Scenario::new()
        .hand(P0, &[NAZGUL])
        .battlefield(P0, &[NAZGUL, GRIZZLY_BEARS])
        .battlefield(P1, &[NAZGUL])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = run(&s, P0, &NAZGUL, vec![]);
    let s = resolve_stack(&choose(&s, P0, vec![bears]));
    for wraith in s.find_all_on_battlefield(P0, &NAZGUL) {
        assert_eq!(pt(&s, wraith), (3, 4), "two abilities, a counter each");
        assert!(s.has_keyword(wraith, Keyword::Deathtouch));
    }
    assert_eq!(pt(&s, bears), (2, 2));
    assert_eq!(pt(&s, bf(&s, P1, &NAZGUL)), (1, 2));
}

/// Nazgûl triggers even if no creature could be chosen.
#[test]
fn nazgul_trigger_without_a_ring_bearer() {
    let s = Scenario::new()
        .hand(P0, &[NAZGUL])
        .card_in_hand(P0, doom())
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &NAZGUL, vec![], Payment::from_pool()));
    let s = respond(&s, P0, "Test Doom", obj(bf(&s, P0, &NAZGUL)));
    let s = resolve_stack(&s);
    assert_eq!(tempted(&s, P0), 1);
    assert_eq!(bearer(&s), None);
}

// ----- Oath of the Grey Host -------------------------------------------------------------

/// Oath of the Grey Host's three chapters.
#[test]
fn oath_of_the_grey_host_chapters() {
    let s = Scenario::new()
        .hand(P0, &[OATH_OF_THE_GREY_HOST])
        .mana(P0, ManaType::Black, 4)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OATH_OF_THE_GREY_HOST,
        vec![],
        Payment::from_pool(),
    ));
    let s = match s.pending {
        Some(_) => choose_targets(&s, P0, vec![Target::Player(P1)]),
        None => s,
    };
    let s = resolve_stack(&s);
    assert_eq!((tokens(&s, P0, "Food"), tokens(&s, P1, "Food")), (1, 1));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
    });
    let s = resolve_stack(&s);
    assert_eq!(life(&s, P1), 17);
    assert_eq!(tokens(&s, P0, "Treasure"), 1);
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
    });
    let s = resolve_stack(&s);
    assert_eq!(tokens(&s, P0, "Spirit"), 3);
    for id in all_tokens(&s) {
        if s.characteristics(id).unwrap().has_subtype("Spirit") {
            assert!(s.object(id).unwrap().tapped);
            assert!(s.has_keyword(id, Keyword::Flying));
        }
    }
    assert!(s.find_in_graveyard(P0, &OATH_OF_THE_GREY_HOST).is_some());
}

// ----- One Ring to Rule Them All ---------------------------------------------------------

/// One Ring to Rule Them All: the Ring-bearer's power is how many cards each
/// player mills; then nonlegendary creatures die (the Ring-bearer is
/// legendary); then each opponent loses life for their own creature cards.
#[test]
fn one_ring_to_rule_them_all_chapters() {
    let s = Scenario::new()
        .hand(P0, &[ONE_RING_TO_RULE_THEM_ALL])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[SERRA_ANGEL])
        .library(P0, &[SWAMP; 9])
        .library(P1, &[LLANOWAR_ELVES; 9])
        .mana(P0, ManaType::Black, 4)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = run(&s, P0, &ONE_RING_TO_RULE_THEM_ALL, vec![]);
    let s = resolve_stack(&choose(&s, P0, vec![bears]));
    assert_eq!(s.player(P0).graveyard.len(), 2);
    assert_eq!(s.player(P1).graveyard.len(), 2);
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
    });
    let s = resolve_stack(&s);
    assert!(s.object(bears).is_some());
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
    });
    let s = resolve_stack(&s);
    assert_eq!(life(&s, P1), 17, "two Elves and the Angel, not the Giant");
    assert_eq!(life(&s, P0), 20);
}

/// One Ring to Rule Them All: with no Ring-bearer nobody mills.
#[test]
fn one_ring_to_rule_them_all_without_a_ring_bearer() {
    let s = Scenario::new()
        .hand(P0, &[ONE_RING_TO_RULE_THEM_ALL])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = run(&s, P0, &ONE_RING_TO_RULE_THEM_ALL, vec![]);
    assert_eq!(tempted(&s, P0), 1);
    assert_eq!(s.player(P0).library.len(), 5);
    assert_eq!(s.player(P1).library.len(), 5);
}

// ----- Orcish Bowmasters -----------------------------------------------------------------

/// Orcish Bowmasters: entering deals 1 damage to any target and amasses.
#[test]
fn orcish_bowmasters_shoot_on_entering() {
    let s = Scenario::new()
        .hand(P0, &[ORCISH_BOWMASTERS])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .mana(P0, ManaType::Black, 2)
        .build();
    let elves = bf(&s, P1, &LLANOWAR_ELVES);
    let s = run(&s, P0, &ORCISH_BOWMASTERS, vec![]);
    let s = resolve_stack(&choose_targets(&s, P0, obj(elves)));
    assert!(s.find_in_graveyard(P1, &LLANOWAR_ELVES).is_some());
    assert_eq!(pt(&s, army(&s, P0).unwrap()), (1, 1));
}

/// Answers each of the Bowmasters' targets with P1, resolves everything and
/// says how many times they shot.
fn shots(s: &GameState) -> i32 {
    let mut s = s.clone();
    let before = life(&s, P1);
    loop {
        s = match s.pending {
            Some(Decision::TriggerTargets { .. }) => {
                choose_targets(&s, P0, vec![Target::Player(P1)])
            }
            None if !s.stack.is_empty() => resolve_top(&s),
            _ => break,
        };
    }
    before - life(&s, P1)
}

/// Orcish Bowmasters: an opponent's draws trigger it one by one, except the
/// first in each of their draw steps; your own never do.
#[test]
fn orcish_bowmasters_punish_extra_draws() {
    // Each draw outside a draw step, the first of the turn included.
    let s = Scenario::new()
        .battlefield(P0, &[ORCISH_BOWMASTERS])
        .card_in_hand(P0, drawing(2))
        .card_in_hand(P1, drawing(2))
        .unknown_library(P0, 5)
        .unknown_library(P1, 9)
        .build();
    let mine = sling(&s, P0, "Test Drawing", vec![]);
    assert!(mine.stack.is_empty() && mine.pending.is_none());
    let theirs = act(&s, GameAction::pass(P0));
    assert_eq!(shots(&sling(&theirs, P1, "Test Drawing", vec![])), 2);
    // Their draw step: the turn's draw is excepted, two more aren't.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Draw && s.priority.is_some()
    });
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P1).hand.len(), 2);
    assert_eq!(shots(&sling(&s, P1, "Test Drawing", vec![])), 2);
}

/// Orcish Bowmasters: a card drawn in the upkeep doesn't use up the draw
/// step's exception, and an opponent's draws in your draw step all count.
#[test]
fn orcish_bowmasters_except_the_first_of_the_draw_step() {
    let at = |step: Step, active: PlayerId| {
        let s = Scenario::new()
            .turn(2)
            .active_player(active)
            .step(step)
            .battlefield(P0, &[ORCISH_BOWMASTERS])
            .card_in_hand(P1, drawing(1))
            .unknown_library(P0, 5)
            .unknown_library(P1, 9)
            .build();
        match s.priority {
            Some(P1) => s,
            _ => act(&s, GameAction::pass(P0)),
        }
    };
    let s = sling(&at(Step::Upkeep, P1), P1, "Test Drawing", vec![]);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::Draw && s.priority.is_some() && s.stack.is_empty()
    });
    assert_eq!(life(&s, P1), 19, "the draw step's own draw is excepted");
    let mine = sling(&at(Step::Draw, P0), P1, "Test Drawing", vec![]);
    assert_eq!(shots(&mine), 1);
}

/// Orcish Bowmasters entering in an opponent's draw step still shoot.
#[test]
fn orcish_bowmasters_enter_in_an_opponents_draw_step() {
    let s = Scenario::new()
        .hand(P0, &[ORCISH_BOWMASTERS])
        .battlefield(P0, &[SWAMP, SWAMP])
        .turn(2)
        .active_player(P1)
        .step(Step::Upkeep)
        .unknown_library(P1, 9)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Draw && s.priority == Some(P0));
    let lands = s.find_all_on_battlefield(P0, &SWAMP);
    let s = cast(&s, P0, &ORCISH_BOWMASTERS, vec![], Payment::tap(&lands));
    assert_eq!(shots(&resolve_top(&s)), 1);
}

// ----- Orcish Medicine -------------------------------------------------------------------

/// Orcish Medicine: your choice of lifelink or indestructible, then amass.
#[test]
fn orcish_medicine_gives_a_chosen_keyword() {
    let s = Scenario::new()
        .hand(P0, &[ORCISH_MEDICINE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = run(&s, P0, &ORCISH_MEDICINE, obj(bears));
    for (i, has, not) in [
        (0, Keyword::Lifelink, Keyword::Indestructible),
        (1, Keyword::Indestructible, Keyword::Lifelink),
    ] {
        let s = resolve_stack(&option(&s, P0, i));
        assert!(s.has_keyword(bears, has) && !s.has_keyword(bears, not));
        assert_eq!(pt(&s, army(&s, P0).unwrap()), (1, 1));
    }
}

// ----- Sam's Desperate Rescue ------------------------------------------------------------

/// Sam's Desperate Rescue returns your creature card and tempts you.
#[test]
fn sams_desperate_rescue_returns_and_tempts() {
    let s = Scenario::new()
        .hand(P0, &[SAMS_DESPERATE_RESCUE])
        .graveyard(P0, &[HILL_GIANT])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .build();
    let theirs = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SAMS_DESPERATE_RESCUE,
            obj(theirs),
            Payment::from_pool()
        )
        .is_err()
    );
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let s = run(&s, P0, &SAMS_DESPERATE_RESCUE, obj(giant));
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
    assert_eq!(tempted(&s, P0), 1);
}

// ----- Sauron, the Necromancer -----------------------------------------------------------

/// Sauron attacks with a Serra Angel in the graveyard: the state with the
/// token attacking.
fn sauron_attacks(tempt_first: bool) -> (GameState, ObjectId, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, &[SAURON_THE_NECROMANCER])
        .graveyard(P0, &[DUNLAND_CREBAIN])
        .card_in_hand(P0, tempting())
        .card_in_hand(P0, doom())
        .build();
    let sauron = bf(&s, P0, &SAURON_THE_NECROMANCER);
    let s = if tempt_first {
        sling(&s, P0, "Test Tempting", vec![])
    } else {
        s
    };
    let s = attack(&at_declare_attackers(&s), P0, &[sauron], P1);
    let s = match s.pending {
        Some(Decision::TriggerTargets { .. }) => {
            let card = s.find_in_graveyard(P0, &DUNLAND_CREBAIN).unwrap();
            choose_targets(&s, P0, obj(card))
        }
        _ => s,
    };
    let s = resolve_top(&s);
    let token = token_named(&s, "Dunland Crebain");
    (s, sauron, token)
}

/// Sauron: the token is a 3/3 black Wraith with menace, tapped and
/// attacking, with the card's abilities; it's exiled at the end step.
#[test]
fn sauron_the_necromancer_raises_an_attacking_wraith() {
    let (s, sauron, token) = sauron_attacks(false);
    assert!(s.has_keyword(sauron, Keyword::Menace));
    exiled(&s, &DUNLAND_CREBAIN);
    assert!(s.object(token).unwrap().tapped);
    assert_eq!(pt(&s, token), (3, 3));
    let c = s.characteristics(token).unwrap();
    assert!(c.has_subtype("Wraith") && !c.has_subtype("Bird") && !c.has_subtype("Horror"));
    assert_eq!(c.colors, vec![mana::Color::Black]);
    assert!(s.has_keyword(token, Keyword::Menace) && s.has_keyword(token, Keyword::Flying));
    // Its enters ability.
    let s = resolve_stack(&s);
    assert_eq!(pt(&s, army(&s, P0).unwrap()), (2, 2));
    let s = to_step(&s, Step::PostcombatMain);
    assert_eq!(life(&s, P1), 20 - 4 - 3);
    assert!(s.object(token).is_some());
    let s = through_end_step(&s);
    assert!(s.object(token).is_none());
}

/// Sauron: as your Ring-bearer he keeps the token, but not once he has died.
#[test]
fn sauron_the_necromancer_keeps_the_wraith_as_ring_bearer() {
    let (s, sauron, token) = sauron_attacks(true);
    let kept = through_end_step(&s);
    assert_eq!(bearer(&kept), Some(sauron));
    assert!(kept.object(token).is_some());
    let s = resolve_stack(&s);
    let s = sling(&s, P0, "Test Doom", obj(sauron));
    let s = through_end_step(&s);
    assert!(s.object(token).is_none());
}

/// Sauron is asked at the end step, not as he attacked: tempted since, he
/// keeps the token; with another Ring-bearer, he doesn't.
#[test]
fn sauron_the_necromancer_is_judged_at_the_end_step() {
    let (s, sauron, token) = sauron_attacks(false);
    let s = resolve_stack(&s);
    let army = army(&s, P0).unwrap();
    let asked = sling(&s, P0, "Test Tempting", vec![]);
    let his = through_end_step(&choose(&asked, P0, vec![sauron]));
    assert!(his.object(token).is_some());
    let other = through_end_step(&choose(&asked, P0, vec![army]));
    assert!(other.object(token).is_none());
}

// ----- Shadow of the Enemy ---------------------------------------------------------------

/// Shadow of the Enemy exiles only creature cards of target player's
/// graveyard; you may cast them with mana of any type, on a later turn too.
#[test]
fn shadow_of_the_enemy_casts_the_exiled_creatures() {
    let s = Scenario::new()
        .hand(P0, &[SHADOW_OF_THE_ENEMY])
        .graveyard(P0, &[HILL_GIANT])
        .graveyard(P1, &[SERRA_ANGEL, GRIZZLY_BEARS, LIGHTNING_BOLT])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, SWAMP])
        .mana(P0, ManaType::Black, 8)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = run(&s, P0, &SHADOW_OF_THE_ENEMY, vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).graveyard.len(), 1);
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
    let bears = exiled(&s, &GRIZZLY_BEARS);
    let s = resolve_stack(&cast_from(&s, P0, bears, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let angel = exiled(&s, &SERRA_ANGEL);
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    let theirs = advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && s.priority == Some(P1)
    });
    assert!(cast_from(&theirs, P1, angel, vec![], free()).is_err());
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
    });
    let lands = s.find_all_on_battlefield(P0, &SWAMP);
    let s = cast_from(&s, P0, angel, vec![], Payment::tap(&lands)).unwrap();
    assert!(
        resolve_stack(&s)
            .find_on_battlefield(P0, &SERRA_ANGEL)
            .is_some()
    );
}

// ----- Shelob's Ambush -------------------------------------------------------------------

/// Shelob's Ambush: +1/+2, deathtouch and a Food.
#[test]
fn shelobs_ambush_pumps_and_cooks() {
    let s = Scenario::new()
        .hand(P0, &[SHELOBS_AMBUSH])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = run(&s, P0, &SHELOBS_AMBUSH, obj(bears));
    assert_eq!(pt(&s, bears), (3, 4));
    assert!(s.has_keyword(bears, Keyword::Deathtouch));
    assert_eq!(tokens(&s, P0, "Food"), 1);
}

// ----- Snarling Warg ---------------------------------------------------------------------

/// Snarling Warg gets +1/+0 (once) while you control a Goblin or Orc.
#[test]
fn snarling_warg_runs_with_goblins_and_orcs() {
    let power = |mine: &[OracleId], theirs: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[SNARLING_WARG])
            .battlefield(P0, mine)
            .battlefield(P1, theirs)
            .build();
        let warg = bf(&s, P0, &SNARLING_WARG);
        assert!(s.has_keyword(warg, Keyword::Menace));
        pt(&s, warg)
    };
    assert_eq!(power(&[GRIZZLY_BEARS], &[GOBLIN_PIKER]), (3, 4));
    assert_eq!(power(&[GOBLIN_PIKER], &[]), (4, 4));
    assert_eq!(power(&[GOBLIN_PIKER, CIRITH_UNGOL_PATROL], &[]), (4, 4));
}

// ----- The Torment of Gollum -------------------------------------------------------------

/// The Torment of Gollum: you choose a nonland card to discard, and amass
/// Orcs 2 even if there was none.
#[test]
fn the_torment_of_gollum_takes_a_nonland_card() {
    let at = |hand: &[OracleId]| {
        let s = Scenario::new()
            .hand(P0, &[THE_TORMENT_OF_GOLLUM])
            .hand(P1, hand)
            .mana(P0, ManaType::Black, 4)
            .build();
        run(&s, P0, &THE_TORMENT_OF_GOLLUM, vec![Target::Player(P1)])
    };
    let s = at(&[SWAMP, HILL_GIANT, GRIZZLY_BEARS]);
    let swamp = s.find_in_hand(P1, &SWAMP).unwrap();
    let pick = |objects| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects,
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(pick(vec![swamp]).is_err());
    assert!(pick(vec![]).is_err());
    let giant = s.find_in_hand(P1, &HILL_GIANT).unwrap();
    let s = resolve_stack(&pick(vec![giant]).unwrap());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(s.player(P1).hand.len(), 2);
    assert_eq!(pt(&s, army(&s, P0).unwrap()), (2, 2));
    let s = at(&[SWAMP]);
    let s = match s.pending {
        Some(_) => resolve_stack(&choose(&s, P0, vec![])),
        None => s,
    };
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(pt(&s, army(&s, P0).unwrap()), (2, 2));
}

// ----- Troll of Khazad-dûm ---------------------------------------------------------------

/// Troll of Khazad-dûm can't be blocked by fewer than three creatures.
#[test]
fn troll_of_khazad_dum_needs_three_blockers() {
    let s = Scenario::new()
        .battlefield(P0, &[TROLL_OF_KHAZAD_DUM])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, LLANOWAR_ELVES])
        .build();
    let troll = bf(&s, P0, &TROLL_OF_KHAZAD_DUM);
    let blockers = [GRIZZLY_BEARS, HILL_GIANT, LLANOWAR_ELVES].map(|c| (bf(&s, P1, &c), troll));
    let s = to_declare_blockers(&attack(&at_declare_attackers(&s), P0, &[troll], P1));
    assert!(try_declare_blocks(&s, P1, &blockers[..1]).is_err());
    assert!(try_declare_blocks(&s, P1, &blockers[..2]).is_err());
    assert!(try_declare_blocks(&s, P1, &blockers).is_ok());
}

/// Troll of Khazad-dûm: swampcycling {1}.
#[test]
fn troll_of_khazad_dum_swampcycles() {
    let s = Scenario::new()
        .hand(P0, &[TROLL_OF_KHAZAD_DUM])
        .library(P0, &[FOREST, SWAMP])
        .mana(P0, ManaType::Black, 1)
        .build();
    let card = s.find_in_hand(P0, &TROLL_OF_KHAZAD_DUM).unwrap();
    let i = ability_index(&s, card, "cycling");
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    let swamp = find_in_library(&s, P0, &SWAMP).unwrap();
    let s = choose(&s, P0, vec![swamp]);
    assert!(s.find_in_hand(P0, &SWAMP).is_some());
    assert!(s.find_in_graveyard(P0, &TROLL_OF_KHAZAD_DUM).is_some());
}

// ----- Uruk-hai Berserker ----------------------------------------------------------------

/// Uruk-hai Berserker: the Ring tempts you as it enters, and it may bear it.
#[test]
fn uruk_hai_berserker_tempts() {
    let (s, uruk) = cast_creature(&URUK_HAI_BERSERKER, "{2}{B}");
    assert_eq!(tempted(&s, P0), 1);
    assert_eq!(bearer(&s), Some(uruk));
}

// ----- Voracious Fell Beast --------------------------------------------------------------

/// Voracious Fell Beast: the opponent sacrifices a creature of their choice
/// for a Food; no creature, no Food.
#[test]
fn voracious_fell_beast_eats_a_creature() {
    let at = |theirs: &[OracleId]| {
        let s = Scenario::new()
            .hand(P0, &[VORACIOUS_FELL_BEAST])
            .battlefield(P1, theirs)
            .mana(P0, ManaType::Black, 6)
            .build();
        run(&s, P0, &VORACIOUS_FELL_BEAST, vec![])
    };
    let s = at(&[GRIZZLY_BEARS, HILL_GIANT]);
    let s = resolve_stack(&choose(&s, P1, vec![bf(&s, P1, &GRIZZLY_BEARS)]));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert_eq!(tokens(&s, P0, "Food"), 1);
    let s = at(&[]);
    assert_eq!(tokens(&s, P0, "Food"), 0);
}

// ----- Witch-king of Angmar --------------------------------------------------------------

/// P1 attacks P0, who controls the Witch-king, with these creatures: the
/// combat damage step, its triggers on the stack.
fn attacked_witch_king(theirs: &[OracleId], attacking: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .battlefield(P0, &[WITCH_KING_OF_ANGMAR])
        .battlefield(P1, theirs)
        .hand(P0, &[SWAMP])
        .build();
    let attackers: Vec<ObjectId> = attacking.iter().map(|c| bf(&s, P1, c)).collect();
    let s = attack(&at_declare_attackers(&s), P1, &attackers, P0);
    to_step(&s, Step::CombatDamage)
}

/// Witch-king of Angmar: once for all the combat damage dealt to you, the
/// opponent sacrifices one of the creatures that dealt it, and the Ring
/// tempts you.
#[test]
fn witch_king_of_angmar_takes_one_that_hit_you() {
    let s = attacked_witch_king(
        &[GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL],
        &[GRIZZLY_BEARS, HILL_GIANT],
    );
    assert_eq!(life(&s, P0), 15);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_stack(&s);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let give = |objects| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P1,
                objects,
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(give(vec![angel]).is_err(), "it dealt you no damage");
    let s = resolve_stack(&give(vec![bf(&s, P1, &GRIZZLY_BEARS)]).unwrap());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert_eq!(bearer(&s), Some(bf(&s, P0, &WITCH_KING_OF_ANGMAR)));
}

/// Witch-king of Angmar: only the creature that hit you can go, and your own
/// combat damage to an opponent doesn't trigger him.
#[test]
fn witch_king_of_angmar_only_for_damage_to_you() {
    let s = attacked_witch_king(&[GRIZZLY_BEARS, SERRA_ANGEL], &[GRIZZLY_BEARS]);
    let s = resolve_stack(&s);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    assert_eq!(tempted(&s, P0), 1);
    let s = Scenario::new()
        .battlefield(P0, &[WITCH_KING_OF_ANGMAR])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let s = hit_unblocked(&s, bf(&s, P0, &WITCH_KING_OF_ANGMAR));
    assert_eq!(life(&s, P1), 15);
    assert!(s.stack.is_empty());
}

/// Witch-king of Angmar: discarding a card makes him indestructible and taps
/// him, even if he's tapped already.
#[test]
fn witch_king_of_angmar_discards_for_indestructible() {
    let s = Scenario::new()
        .battlefield(P0, &[WITCH_KING_OF_ANGMAR])
        .hand(P0, &[SWAMP, FOREST])
        .card_in_hand(P0, doom())
        .build();
    let king = bf(&s, P0, &WITCH_KING_OF_ANGMAR);
    let i = ability_index(&s, king, "indestructible");
    assert!(activate(&s, P0, king, i, vec![], Payment::default()).is_err());
    let discarding = |s: &GameState, card: &OracleId| {
        let payment = Payment {
            additional: vec![AdditionalCost::Discard(s.find_in_hand(P0, card).unwrap())],
            ..Payment::default()
        };
        resolve_top(&activate(s, P0, king, i, vec![], payment).unwrap())
    };
    let s = discarding(&s, &SWAMP);
    assert!(s.object(king).unwrap().tapped);
    assert!(s.has_keyword(king, Keyword::Indestructible));
    let s = discarding(&s, &FOREST);
    let s = sling(&s, P0, "Test Doom", obj(king));
    assert!(s.object(king).is_some());
}

/// Gollum tempts you as he's returned to his owner's hand.
#[test]
fn gollum_patient_plotter_tempts_as_hes_returned_to_hand() {
    let bounce = spell(
        "Test Bounce",
        vec![TargetSpec::creature()],
        Effect::ReturnToHand(Objects::Target(0)),
    );
    let s = Scenario::new()
        .battlefield(P0, &[GOLLUM_PATIENT_PLOTTER, LLANOWAR_ELVES])
        .card_in_hand(P0, bounce)
        .card_in_hand(P0, doom())
        .build();
    let gollum = bf(&s, P0, &GOLLUM_PATIENT_PLOTTER);
    let s = resolve_stack(&sling(&s, P0, "Test Bounce", obj(gollum)));
    assert_eq!(tempted(&s, P0), 1);
    assert_eq!(bearer(&s), Some(bf(&s, P0, &LLANOWAR_ELVES)));
}

/// Gollum, Scheming Guide attacking with these cards on top of the library,
/// kept in this order, his controller having chosen land (0) or nonland (1).
fn gollum_asks(top: &[OracleId], kind: usize) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[GOLLUM_SCHEMING_GUIDE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, top)
        .build();
    let gollum = bf(&s, P0, &GOLLUM_SCHEMING_GUIDE);
    let s = resolve_top(&attack(&to_declare_attackers(&s), P0, &[gollum], P1));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::OrderCards { cards, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected cards to order, got {:?}", s.pending);
    };
    let s = act(
        &s,
        GameAction::ChooseObjects {
            player: P0,
            objects: cards,
        },
    );
    assert_eq!(
        queries::choice_labels(&s),
        ["A land card", "A nonland card"]
    );
    option(&s, P0, kind)
}

/// Guessed right, he leaves combat; guessed wrong, his controller draws the
/// card and he can't be blocked.
#[test]
fn gollum_scheming_guide_plays_the_riddle_game() {
    let top = |s: &GameState| {
        let id = *s.player(P0).library.last().unwrap();
        s.object(id).unwrap().card.name.to_string()
    };
    for kind in [0, 1] {
        let s = gollum_asks(&[FOREST, HILL_GIANT, SWAMP], kind);
        let gollum = bf(&s, P0, &GOLLUM_SCHEMING_GUIDE);
        let kind_named = ["a land card", "a nonland card"][kind];
        assert_eq!(
            queries::choice_labels(&s),
            [
                format!("Guess that it is {kind_named}"),
                format!("Guess that it isn't {kind_named}")
            ]
        );
        assert_eq!(s.pending.as_ref().unwrap().player(), P1);
        let is_land = top(&s) != "Hill Giant";
        // Option 0 is "it is the chosen kind".
        let right = usize::from(is_land != (kind == 0));
        let guessed = option(&s, P1, right);
        let attacking = |s: &GameState| {
            !s.objects_matching(&ObjectFilter::creature().attacking(), P0, None)
                .is_empty()
        };
        assert!(!attacking(&guessed));
        assert!(guessed.player(P0).hand.is_empty());
        let fooled = option(&s, P1, 1 - right);
        assert!(attacking(&fooled));
        assert_eq!(fooled.player(P0).hand.len(), 1);
        let bears = bf(&fooled, P1, &GRIZZLY_BEARS);
        let s = to_declare_blockers(&fooled);
        assert!(try_declare_blocks(&s, P1, &[(bears, gollum)]).is_err());
    }
}
