//! Clash (keyword action 701.30): "clash with an opponent", "if you win",
//! "whenever you clash (and win)".

use crate::common::*;
use mtg_engine::*;

fn costing(name: &str, cost: &str) -> CardDefinition {
    CardDefinition::sorcery(OracleId::new(format!("test-{name}")), name, cost)
}

/// A {0} sorcery: `before`, then clash, then "if you win, `won`".
fn clash_spell(before: Vec<Effect>, won: Effect) -> CardDefinition {
    let mut steps = before;
    steps.push(Effect::clash());
    steps.push(Effect::when(Condition::won_clash(), won));
    CardDefinition::sorcery(OracleId::new("test-clasher"), "Clasher", "{0}")
        .spell(vec![], Effect::seq(steps))
}

fn gain(n: i32) -> Effect {
    Effect::GainLife {
        player: PlayerRef::Controller,
        amount: Amount::Fixed(n),
    }
}

/// P0's and P1's top cards have these mana costs; P0 holds `spell`.
fn position(spell: CardDefinition, p0_top: &str, p1_top: &str) -> GameState {
    Scenario::new()
        .card_in_hand(P0, spell)
        .card_in_library(P0, costing("Mine", p0_top))
        .card_in_library(P0, costing("Mine Below", "{0}"))
        .card_in_library(P1, costing("Theirs", p1_top))
        .card_in_library(P1, costing("Theirs Below", "{0}"))
        .build()
}

fn cast_clasher(s: &GameState) -> GameState {
    let id = s.find_in_hand_named(P0, "Clasher").unwrap();
    resolve_top(&cast_from(s, P0, id, vec![], Payment::default()).unwrap())
}

/// Answers both players' top-or-bottom choices (APNAP: P0 first), `true`
/// putting the card on the bottom.
fn place(s: &GameState, p0_bottom: bool, p1_bottom: bool) -> GameState {
    let s = option(s, P0, usize::from(p0_bottom));
    option(&s, P1, usize::from(p1_bottom))
}

fn top_name(s: &GameState, p: PlayerId) -> String {
    let top = s.player(p).library[0];
    s.object(top).unwrap().card.name.clone()
}

/// Rules 701.30b-d: both players reveal; the greater mana value wins, and
/// "if you win" follows.
#[test]
fn rule_701_30d_greater_mana_value_wins() {
    let s = cast_clasher(&position(clash_spell(vec![], gain(5)), "{3}", "{1}{G}"));
    // Rule 701.30c: the active player decides first.
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            player: P0,
            choice: EffectChoice::TopOrBottom { clash: true, .. },
            ..
        })
    ));
    assert_prompt_readable("clash", &s);
    let s = place(&s, false, false);
    assert_eq!(s.player(P0).life, 25);
    assert_eq!(top_name(&s, P0), "Mine");
    assert_eq!(top_name(&s, P1), "Theirs");
}

/// Rule 701.30d: a tie, or a lower mana value, isn't a win.
#[test]
fn rule_701_30d_a_tie_wins_for_nobody() {
    let s = place(
        &cast_clasher(&position(clash_spell(vec![], gain(5)), "{2}", "{1}{G}")),
        false,
        false,
    );
    assert_eq!(s.player(P0).life, 20);
    let s = place(
        &cast_clasher(&position(clash_spell(vec![], gain(5)), "{1}", "{1}{G}")),
        false,
        false,
    );
    assert_eq!(s.player(P0).life, 20);
}

/// Rules 701.30a / 701.30c: each player may put their revealed card on the
/// bottom of their library.
#[test]
fn rule_701_30c_each_player_chooses_top_or_bottom() {
    let s = place(
        &cast_clasher(&position(clash_spell(vec![], gain(5)), "{3}", "{1}")),
        true,
        false,
    );
    assert_eq!(top_name(&s, P0), "Mine Below");
    let bottom = *s.player(P0).library.last().unwrap();
    assert_eq!(s.object(bottom).unwrap().card.name, "Mine");
    assert_eq!(top_name(&s, P1), "Theirs");
    assert_eq!(s.player(P0).life, 25);
}

/// Rule 701.30d: a player whose library is empty reveals nothing; the
/// other player's card is greater than every other card revealed.
#[test]
fn rule_701_30d_against_an_empty_library() {
    let s = Scenario::new()
        .card_in_hand(P0, clash_spell(vec![], gain(5)))
        .card_in_library(P0, costing("Mine", "{0}"))
        .build();
    let s = cast_clasher(&s);
    let s = option(&s, P0, 0);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).life, 25);
}

/// Rules 701.30 / 608.2c: the clash moves nothing the instructions around
/// it refer to: "those creatures" after a clash are the tokens created
/// before it.
#[test]
fn rule_701_30c_clash_names_nothing_it_moves() {
    let elf = CardDefinition::creature_token("Elf Warrior", &[], &["Elf", "Warrior"], 1, 1);
    let spell = clash_spell(
        vec![Effect::create_tokens(elf, 2).named("created")],
        Effect::gain_keyword(Objects::named("created"), Keyword::Deathtouch),
    );
    let s = place(&cast_clasher(&position(spell, "{3}", "{1}")), true, true);
    let elves: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Elf Warrior Token")
        .collect();
    assert_eq!(elves.len(), 2);
    for elf in elves {
        assert!(s.has_keyword(elf, Keyword::Deathtouch));
    }
}

/// Rules 701.30d / 608.2c: "if you win, repeat this process" repeats only
/// while the clash of each pass is won.
#[test]
fn rule_701_30d_repeat_while_winning() {
    let spell = CardDefinition::sorcery(OracleId::new("test-clasher"), "Clasher", "{0}").spell(
        vec![],
        Effect::RepeatWhile {
            effect: Box::new(Effect::seq(vec![gain(1), Effect::clash()])),
            condition: Condition::won_clash_this_process(),
        },
    );
    let s = Scenario::new()
        .card_in_hand(P0, spell)
        .card_in_library(P0, costing("Big", "{5}"))
        .card_in_library(P0, costing("Small", "{0}"))
        .card_in_library(P1, costing("Theirs", "{1}"))
        .card_in_library(P1, costing("Theirs Too", "{1}"))
        .build();
    let s = cast_clasher(&s);
    // First pass: 5 beats 1; P0 puts the 5 on the bottom.
    let s = place(&s, true, false);
    // Second pass: 0 loses to 1; the process ends.
    let s = place(&s, false, false);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).life, 22);
}

/// Rule 701.30b: "whenever you clash" triggers when an opponent's spell
/// makes you clash; "and win" only when you win; "if you won" reads it.
#[test]
fn rule_701_30b_whenever_you_clash_triggers_for_either_player() {
    let echoes = CardDefinition::enchantment(OracleId::new("test-echoes"), "Echoes", "{G}")
        .with_ability(
            Ability::triggered(
                Trigger::clashes(Who::You, false),
                vec![],
                Effect::seq(vec![
                    gain(1),
                    Effect::when(Condition::won_triggering_clash(), gain(10)),
                ]),
            )
            .with_text("Whenever you clash, you gain 1 life. If you won, you gain 10 life."),
        )
        .with_ability(
            Ability::triggered(Trigger::clashes(Who::You, true), vec![], gain(100))
                .with_text("Whenever you clash and win, you gain 100 life."),
        );
    let s = Scenario::new()
        .permanent(P1, echoes)
        .card_in_hand(P0, clash_spell(vec![], gain(5)))
        .card_in_library(P0, costing("Mine", "{1}"))
        .card_in_library(P1, costing("Theirs", "{4}"))
        .build();
    let s = place(&cast_clasher(&s), false, false);
    assert_eq!(s.player(P0).life, 20);
    // Both of P1's triggers: they clashed, and won.
    let s = resolve_stack(&s);
    assert_eq!(s.player(P1).life, 131);
}
