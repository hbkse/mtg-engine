//! Voting (rule 701.38).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::mechanics::vote::VoteFor;
use mtg_engine::*;

fn ballot(text: Effect) -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-ballot"), "Test Ballot", "{0}")
        .with_ability(Ability::activated(vec![], vec![], text).with_text("{0}: Vote."))
}

/// "You gain 1 life for each vote for the first choice, 10 for the second."
fn tally() -> Effect {
    Effect::seq(vec![
        gain(PlayerRef::Controller, Amount::votes(0)),
        gain(
            PlayerRef::Controller,
            Amount::Scaled(Box::new(Amount::votes(1)), 10),
        ),
    ])
}

fn gain(player: PlayerRef, amount: Amount) -> Effect {
    Effect::GainLife { player, amount }
}

fn player_with(p: PlayerId, abilities: Vec<StaticAbility>, scenario: Scenario) -> Scenario {
    let mut card = CardDefinition::artifact(OracleId::new("test-voter"), "Test Voter", "{0}");
    for a in abilities {
        card = card.with_ability(Ability::Static(a));
    }
    scenario.permanent(p, card)
}

fn put_to_vote(scenario: Scenario, text: Effect) -> GameState {
    let s = scenario.permanent(P0, ballot(text)).build();
    let id = s.find_on_battlefield_named(P0, "Test Ballot").unwrap();
    resolve_top(&activate(&s, P0, id, 0, vec![], Payment::from_pool()).unwrap())
}

fn asked(s: &GameState) -> PlayerId {
    s.pending.as_ref().expect("a vote").player()
}

/// Rule 701.38a: each player votes, starting with the one named, and the
/// votes are counted for each choice.
#[test]
fn each_player_votes_starting_with_you() {
    let s = put_to_vote(
        Scenario::new(),
        Effect::seq(vec![Effect::vote(&["time", "money"]), tally()]),
    );
    assert_eq!(asked(&s), P0);
    assert_eq!(queries::choice_labels(&s), ["time", "money"]);
    let s = option(&s, P0, 0);
    assert_eq!(asked(&s), P1);
    let both = option(&s, P1, 0);
    assert_eq!(both.player(P0).life, 22);
    let split = option(&s, P1, 1);
    assert_eq!(split.player(P0).life, 31);
}

/// Rule 701.38a: "if [a] gets more votes" isn't so when they're tied; with
/// the most votes or tied for most is each of them.
#[test]
fn more_votes_and_the_most_votes() {
    let s = put_to_vote(
        Scenario::new(),
        Effect::seq(vec![
            Effect::vote_for_color(&[Color::Blue, Color::Black, Color::Red]),
            Effect::when(
                Condition::more_votes(0, 1),
                gain(PlayerRef::Controller, Amount::Fixed(1)),
            ),
            Effect::when(
                Condition::most_votes(0),
                gain(PlayerRef::Controller, Amount::Fixed(10)),
            ),
            Effect::when(
                Condition::most_votes(1),
                gain(PlayerRef::Controller, Amount::Fixed(100)),
            ),
            Effect::when(
                Condition::most_votes(2),
                gain(PlayerRef::Controller, Amount::Fixed(1000)),
            ),
        ]),
    );
    assert_eq!(queries::choice_labels(&s), ["blue", "black", "red"]);
    let s = option(&s, P0, 0);
    assert_eq!(option(&s, P1, 1).player(P0).life, 130);
    assert_eq!(option(&s, P1, 0).player(P0).life, 31);
}

/// "For each money vote, [the voter ...]": once for each vote, the voter
/// known.
#[test]
fn an_instruction_for_each_vote_knows_the_voter() {
    let s = put_to_vote(
        Scenario::new(),
        Effect::seq(vec![
            Effect::vote(&["time", "money"]),
            Effect::for_each_vote(1, gain(PlayerRef::ThatPlayer, Amount::Fixed(1))),
        ]),
    );
    let s = option(&option(&s, P0, 0), P1, 1);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 21));
}

/// A secret vote is seen only by who cast it until every vote is; then all
/// are revealed.
#[test]
fn secret_votes_are_revealed_together() {
    let s = put_to_vote(
        Scenario::new(),
        Effect::seq(vec![
            Effect::vote(&["truth", "consequences"]).secretly(),
            tally(),
        ]),
    );
    let s = option(&s, P0, 1);
    assert_eq!(asked(&s), P1);
    let votes = |s: &GameState| s.paused_resolution.as_ref().unwrap().ctx.votes.clone();
    assert_eq!(votes(&s)[0].vote, VoteFor::Choice(1));
    assert_eq!(votes(&s.view_for(P0)).len(), 1);
    assert!(votes(&s.view_for(P1)).is_empty());
    let log = |s: &GameState| queries::log_text(s).join("\n");
    assert!(!log(&s).contains("consequences"), "{}", log(&s));
    let s = option(&s, P1, 0);
    assert!(log(&s).contains("consequences") && log(&s).contains("truth"));
    assert_eq!(s.player(P0).life, 31);
}

/// Votes for permanents: "a creature you don't control" is about the
/// ability's controller whoever votes; each with the most votes or tied.
#[test]
fn votes_for_permanents() {
    let vote = |up_to_one| {
        let filter = ObjectFilter::creature().opponent_controls();
        let vote = if up_to_one {
            Effect::vote_for_up_to_one(filter)
        } else {
            Effect::vote_for_object(filter)
        };
        Effect::seq(vec![vote, Effect::Destroy(Objects::MostVoted)])
    };
    let two = || Scenario::new().battlefield(P1, &[GRIZZLY_BEARS, GIANT_SPIDER]);
    let s = put_to_vote(two().battlefield(P0, &[HILL_GIANT]), vote(false));
    let (bears, spider) = (
        s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap(),
        s.find_on_battlefield(P1, &GIANT_SPIDER).unwrap(),
    );
    let s = choose(&s, P0, vec![bears]);
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let theirs = |objects| {
        engine::apply(
            &s,
            GameAction::ChooseObjects {
                player: P1,
                objects,
            },
            &ApplyFlags::default(),
        )
    };
    assert!(theirs(vec![giant]).is_err() && theirs(vec![]).is_err());
    let on_table = |s: &GameState| {
        [&GRIZZLY_BEARS, &GIANT_SPIDER].map(|c| s.find_on_battlefield(P1, c).is_some())
    };
    assert_eq!(on_table(&choose(&s, P1, vec![bears])), [false, true]);
    assert_eq!(on_table(&choose(&s, P1, vec![spider])), [false, false]);
    // One candidate leaves nothing to choose, unless they may abstain.
    let one = || Scenario::new().battlefield(P1, &[GRIZZLY_BEARS]);
    let s = put_to_vote(one(), vote(false));
    assert!(s.pending.is_none() && !on_table(&s)[0]);
    let s = put_to_vote(one(), vote(true));
    let s = choose(&choose(&s, P0, vec![]), P1, vec![]);
    assert!(s.pending.is_none() && on_table(&s)[0]);
}

/// "Votes for another player": with two players, the other one; "each vote
/// [a player] received".
#[test]
fn votes_for_players() {
    let received = || Effect::ForEachPlayer {
        players: PlayerRef::EachPlayer,
        effect: Box::new(gain(
            PlayerRef::ThatPlayer,
            Amount::votes_for_player(PlayerRef::ThatPlayer),
        )),
    };
    let s = put_to_vote(
        Scenario::new(),
        Effect::seq(vec![
            Effect::vote_for_player(PlayerRef::EachOtherThanThatPlayer).secretly(),
            received(),
        ]),
    );
    assert_eq!((s.player(P0).life, s.player(P1).life), (21, 21));
    let s = put_to_vote(
        Scenario::new(),
        Effect::seq(vec![
            Effect::vote_for_player(PlayerRef::EachPlayer),
            received(),
        ]),
    );
    let s = option(&option(&s, P0, 0), P1, 0);
    assert_eq!((s.player(P0).life, s.player(P1).life), (22, 20));
}

/// Rule 701.38d: additional votes are cast as the player would otherwise
/// vote; those they must and those they may.
#[test]
fn additional_votes() {
    let text = || Effect::seq(vec![Effect::vote(&["time", "money"]), tally()]);
    let s = put_to_vote(
        player_with(P0, vec![StaticAbility::additional_vote()], Scenario::new()),
        text(),
    );
    let s = option(&option(&s, P0, 0), P0, 1);
    assert_eq!(asked(&s), P1);
    assert_eq!(option(&s, P1, 0).player(P0).life, 32);
    let s = put_to_vote(
        player_with(
            P1,
            vec![
                StaticAbility::may_vote_additional_time(),
                StaticAbility::may_vote_additional_time(),
            ],
            Scenario::new(),
        ),
        text(),
    );
    let s = option(&option(&s, P0, 0), P1, 0);
    assert!(
        queries::pending_description(&s)
            .unwrap()
            .text
            .contains("ote an additional time")
    );
    let s = option(&option(&s, P1, 1), P1, 0);
    let s = option(&s, P1, 0);
    assert_eq!(s.player(P0).life, 23, "one of the two");
}

/// "You choose how each player votes this turn": the latest such effect
/// wins; whether to vote an additional time stays the voter's choice.
#[test]
fn another_player_chooses_the_votes() {
    let chosen_by = |p| {
        player_with(
            p,
            vec![StaticAbility::chooses_votes_of(ControllerFilter::Any)],
            player_with(
                P1,
                vec![StaticAbility::may_vote_additional_time()],
                Scenario::new(),
            ),
        )
    };
    let text = || Effect::seq(vec![Effect::vote(&["time", "money"]), tally()]);
    let s = put_to_vote(chosen_by(P0), text());
    let s = option(&s, P0, 0);
    assert_eq!(asked(&s), P0, "the opponent's vote");
    let s = option(&s, P0, 0);
    assert_eq!(asked(&s), P1, "whether to vote again");
    let s = option(&s, P1, 1);
    assert_eq!(asked(&s), P0);
    assert_eq!(option(&s, P0, 0).player(P0).life, 23);
    let s = put_to_vote(chosen_by(P1), text());
    assert_eq!(asked(&s), P1);
}

/// "Whenever players finish voting" sees who voted for what.
#[test]
fn whenever_players_finish_voting() {
    let keeper = CardDefinition::enchantment(OracleId::new("test-keeper"), "Test Keeper", "{0}")
        .with_ability(Ability::triggered(
            Trigger::players_finish_voting(),
            vec![],
            Effect::seq(vec![
                gain(
                    PlayerRef::OpponentsVoting { for_yours: true },
                    Amount::Fixed(1),
                ),
                gain(
                    PlayerRef::OpponentsVoting { for_yours: false },
                    Amount::Fixed(10),
                ),
            ]),
        ));
    let s = put_to_vote(
        player_with(
            P1,
            vec![StaticAbility::additional_vote()],
            Scenario::new().permanent(P0, keeper.clone()),
        ),
        Effect::vote(&["time", "money"]),
    );
    let s = option(&s, P0, 0);
    let vote = |a, b| {
        let s = option(&option(&s, P1, a), P1, b);
        assert_eq!(s.stack.len(), 1);
        resolve_stack(&s).player(P1).life
    };
    assert_eq!(vote(0, 0), 21);
    assert_eq!(vote(1, 1), 30);
    assert_eq!(vote(0, 1), 31);
    // Nothing to vote for: nobody voted.
    let s = put_to_vote(
        Scenario::new().permanent(P0, keeper),
        Effect::vote_for_object(ObjectFilter::creature()),
    );
    assert!(s.stack.is_empty() && s.pending.is_none());
}
