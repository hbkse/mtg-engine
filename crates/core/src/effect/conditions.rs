//! What is asked as an effect applies or an ability triggers ("if", "as long as", rules 603.4, 608.2c).

use super::{Aggregate, Amount, Objects, PlayerRef};
use crate::event::{EventFilter, EventKind, EventPredicate, Window};
use crate::target::ObjectFilter;
use crate::walk;
use crate::walk::Walk;
use serde::{Deserialize, Serialize};

/// A condition on the game state, evaluated when the effect runs
/// (or, for triggered abilities, also when the ability triggers: rule 603.4).
#[allow(clippy::large_enum_variant)]
#[derive(
    Clone,
    Debug,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
#[walk(node = condition)]
pub enum Condition {
    /// "If you [win the bidding]", "if that player is you": both references
    /// name the same one player.
    SamePlayer(PlayerRef, PlayerRef),
    /// "If you're the monarch" (rule 726.1): one of these players is.
    IsMonarch(PlayerRef),
    /// "If you were the monarch as the turn began": one of these players
    /// was, whoever is now.
    WasMonarchAsTurnBegan(PlayerRef),
    /// "if this spell/permanent was kicked" (rule 702.33e; 607.2i: linked
    /// to the kicker ability, it asks whether that cost was paid).
    Kicked,
    /// "If it was kicked with its [A] kicker" (rule 702.33f): the kicker
    /// cost at this position (0 for [A], 1 for [B]) was paid; linked to
    /// that kicker ability.
    KickedWith(usize),
    /// Rules 700.1 / 603.10: an event matching the pattern happened in the
    /// window ("if you attacked this turn", "if a creature died this
    /// turn", "if an opponent was dealt noncombat damage last turn").
    Happened {
        event: EventFilter,
        window: Window,
    },
    /// "If it would [do something]", about a spell on the stack: resolved
    /// right now, it would make an event matching the pattern happen,
    /// whatever anyone chooses in it and however its random picks come out
    /// (`engine::suppose`). The event is its own doing with
    /// `EventPredicate::CauseControlledBy`.
    WouldResolvingCause {
        spell: Objects,
        event: Box<EventFilter>,
    },
    /// "during your turn".
    YourTurn,
    /// "As long as you have an enduring story" / "if you have an enduring
    /// story" (rule 702.195b).
    YouHaveEnduringStory,
    /// "As long as you have the city's blessing" / "if you have the city's
    /// blessing" (rule 702.131c).
    YouHaveCitysBlessing,
    /// "During combat" (rule 506.8c: during any combat phase this turn)
    /// or, with `before_blockers`, "during combat before blockers are
    /// declared" (506.8b: before the declare blockers step begins). As an
    /// activation condition, "activate only during combat" (506.8g).
    DuringCombat {
        before_blockers: bool,
    },
    /// A spell or ability that targets an object matching the filter is
    /// resolving (rule 115.1): "if a spell or ability that targets that
    /// creature would cause a source to deal damage", as the condition of a
    /// prevention effect.
    ResolvingTargets(ObjectFilter),
    /// "During combat after blockers are declared" (rule 506.8b): once the
    /// declare blockers step of this combat has begun; 506.8f: never in a
    /// combat whose declare blockers step is skipped.
    DuringCombatAfterBlockers,
    /// "Once during each of your turns, you may play ..." (rule 601.3: the
    /// effect allowing it limits it): the source's permission hasn't been
    /// used this turn.
    PermissionUnusedThisTurn,
    /// "After [the active player's] upkeep step" (rule 503.2: once the
    /// turn's first upkeep step has ended, additional upkeep steps
    /// included).
    AfterUpkeep,
    /// "Before attackers are declared" (rule 506.8a: before the declare
    /// attackers step begins; 506.8d: of the turn's first combat; 506.8e:
    /// if the turn has no combat, before its first main phase ends).
    BeforeAttackersDeclared,
    /// "Only before the combat damage step" (rule 506.8d: of the turn's
    /// first combat; 506.8e: if that combat has no combat damage step,
    /// before its declare attackers step ends; if the turn has no combat,
    /// before its first main phase ends).
    BeforeCombatDamageStep,
    /// "During [your upkeep]" (with `YourTurn`): the current step is this
    /// one.
    DuringStep(crate::turn::Step),
    /// All of these hold.
    All(Vec<Condition>),
    /// At least one of these holds ("if you've scried or surveilled this
    /// turn").
    Any(Vec<Condition>),
    /// "This is in [one of these zones]", the object it is now (rules
    /// 113.6b, 400.7: one that has changed zones since is another object):
    /// "if [this] is in the command zone or on the battlefield" (eminence).
    /// A static ability under it that names the command zone works there.
    ThisIsIn(Vec<crate::target::FilterZone>),
    /// "If this spell was cast from a graveyard" (rule 601.2a: the card
    /// moved from that zone to the stack).
    CastFromGraveyard,
    /// "[You may cast this card from your graveyard.] If you do" / "if you
    /// cast it this way" (rules 601.3, 400.7d): cast by its own ability
    /// that says so, not by another permission.
    CastByItsPermission,
    /// "As long as [anchor word] was chosen" (rule 614.12c): the source's
    /// as-enters anchor word choice (0 or 1), or the combination of
    /// abilities chosen (`Ability::as_enters_choose_abilities`). Rule
    /// 607.2m: an ability preceded by an anchor word is linked to the
    /// ability that chose it.
    AnchorWordChosen(usize),
    /// "If [Goblin] was chosen" (rules 607.2d, 614.12a): the source's
    /// chosen type (a creature type, or a basic land type) as it entered
    /// is this one; none chosen, it isn't ("choose white Citizen, blue
    /// Camarid, ... create a token of the chosen color and type").
    ChosenTypeIs(String),
    /// The color chosen as this resolves, or the source's chosen color, is
    /// this one (rules 105.4, 607.2d).
    ChosenColorIs(crate::mana::Color),
    /// "The chosen color" names a color (rule 607.2d: the source's color
    /// chosen as it entered): a permanent put onto the battlefield without
    /// its as-enters choice has none, and a state trigger about the chosen
    /// color (603.8, "when you control no permanents of the chosen color")
    /// stays quiet while this is false.
    ColorChosen,
    /// A number was chosen for the source (rule 607.2d, linked to its
    /// choice): while this is false, "the chosen number" is undefined, so
    /// what refers to it does nothing (607.5a: a permanent that became a copy
    /// after it entered). `Amount::ChosenNumber` alone is then 0.
    NumberChosen,
    /// "X is [amount] as you cast this spell" (rule 107.3c), in an
    /// `Ability::CastOnly`: the X announced for the spell's cost is that
    /// number; when the cost with {X} isn't paid, X is still that number.
    XIs(Box<Amount>),
    /// "If it was cast" (rule 601.2i), whoever cast it.
    WasCast,
    /// "If you cast it" (rules 601.2a, 601.2i): you, not another player whose
    /// spell you've gained control of since. "Another spell you've cast this
    /// turn" counts this one when it holds.
    YouCastIt,
    /// "If you cast it any time a sorcery couldn't have been cast" (rule
    /// 307.5a), carried from the spell to the permanent it became.
    CastWhenSorceryCouldnt,
    /// "If [condition] as you cast this spell" (rule 601.2i): the condition
    /// is judged as the spell becomes cast (for its caster, with the card
    /// as "this") and the result kept on the spell; as it resolves, this
    /// holds if it held then (608.2h: not judged again) and it was "you" who
    /// cast it (`YouCastIt`).
    WhenCast(Box<Condition>),
    /// "If you cast it from your hand", "if this spell was cast from your
    /// hand" (rule 601.2a): you cast it (`YouCastIt`), and from your own
    /// hand, not another player's.
    CastFromHand,
    /// "If this spell was cast using teamwork" (rule 702.194b: its caster
    /// declared the intention to pay its teamwork cost).
    CastUsingTeamwork,
    /// "If its [sneak / evoke] cost was paid", "if it was cast using
    /// web-slinging" (rule 118.9: that alternative cost was paid to cast
    /// the spell it is or was; 702.190b, 702.74a, 702.188a), carried from the
    /// spell to the permanent it became (400.7d).
    AlternativeCostPaid(crate::action::AlternativeCost),
    /// "If a cycling ability of [filter card] would cause [this]" (rules
    /// 702.29a, 608.2, 614.1a): the spell or ability being resolved now is
    /// a cycling ability (typecycling included) whose source matches. For
    /// a replacement of a draw that instruction causes ("if a cycling
    /// ability of another nonland card would cause you to draw a card");
    /// that source is then `Objects::Affected` for what happens instead.
    ResolvingCyclingAbilityOf(crate::target::ObjectFilter),
    /// "If a [modular] triggered ability would [do this]" (rules 608.2,
    /// 614.1a): the ability being resolved now is a triggered ability of
    /// that keyword (`mechanics::triggered_keyword`), whoever controls it.
    ResolvingTriggeredAbilityOf(crate::ability::KeywordAbility),
    /// "If the gift was promised" / "if its gift cost was paid" (rules
    /// 702.174b, 702.174k), of the spell the source is or was.
    GiftPromised,
    /// Rules 702.175a-b: "if its offspring cost was paid", of the spell
    /// the source is or was: the offspring ability at this position among
    /// its offspring abilities (each instance triggers only on its own
    /// payment).
    OffspringPaid(usize),
    /// "If this spell's additional cost was paid" (rule 118.8b: its
    /// optional additional cost, `Ability::OptionalAdditionalCost`), carried
    /// from the spell to the permanent it became (400.7d). "If a [quality] was
    /// beheld" is this too: what was beheld may have changed since (701.4b).
    AdditionalCostPaid,
    /// "If [the option] was [sacrificed / paid]" for a spell's cost with
    /// several options (rules 118.8, 601.2b, `Cost::OneOf`): the option at
    /// this position was the one paid ("sacrifice a creature or sacrifice a
    /// modified creature. If the modified creature was sacrificed": the
    /// second option, whatever the creature sacrificed for the first was),
    /// carried from the spell to its copies (707.10) and to the permanent
    /// it became (400.7d).
    CostOptionPaid(usize),
    /// "If you sacrificed a permanent this way" (this resolution).
    YouSacrificedThisWay,
    /// Rule 732.1: "if it's day" / "if it's night" / "if it's neither day
    /// nor night" (`None`). Build it with `Condition::is_day` / `is_night`.
    DayNight(Option<crate::mechanics::day_night::DayNight>),
    /// A computed number is at least `n` ("if X is 10 or more", "if you
    /// have 30 or more life", "if creatures you control have total power 8
    /// or greater").
    AmountAtLeast {
        amount: Amount,
        n: i32,
    },
    /// "If you've completed a dungeon" / "if you haven't completed Tomb of
    /// Annihilation" (`Not`) (rule 309.7): the controller has completed this
    /// dungeon, or any, this game.
    CompletedDungeon(Option<crate::card::OracleId>),
    /// A computed number is exactly `n` ("if that player has exactly 13
    /// life").
    AmountEquals {
        amount: Amount,
        n: i32,
    },
    /// A computed number is a prime number ("if you control a prime number
    /// of lands"): arithmetic over the integers of rule 107.1, no rule of
    /// its own; 0, 1 and negative numbers aren't prime.
    AmountIsPrime(Amount),
    /// A computed number is odd ("count the number of permanents. If the
    /// number is odd, ..."): arithmetic, as `AmountIsPrime`; 0 is even.
    AmountIsOdd(Amount),
    /// The first object `what` denotes matches the filter, judged by how it
    /// is now or last existed (rule 608.2h): "if it's a creature card",
    /// "if this creature is attacking", "if it was attacking".
    Matches {
        what: Objects,
        filter: ObjectFilter,
    },
    /// The first spell or ability `what` denotes is what a "target spell or
    /// ability [...]" phrase describes ("if it's controlled by the chosen
    /// player and if it targets you or a permanent you control"), asked of
    /// it as it is now (rules 608.2c, 115.9b). Whether it could be targeted
    /// doesn't matter.
    SpellOrAbilityMatches {
        what: Objects,
        filter: crate::target::TargetFilter,
    },
    Not(Box<Condition>),
    /// "If [a player among `players`] ..." ("if an opponent has more cards
    /// in hand than you"): the condition holds for at least one of them,
    /// with `PlayerRef::ThatPlayer` / `ControllerFilter::ThatPlayer` bound
    /// to that player (rule 102.2: in a two-player game, "an opponent" is
    /// the other player; in multiplayer each opponent is asked about).
    ForAnyPlayer {
        players: PlayerRef,
        condition: Box<Condition>,
    },
}

/// Rule 601.2i: what the spell's text judges "as you cast this spell"
/// (`Condition::WhenCast`, `Amount::WhenCast`).
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum WhenCast {
    Condition(Condition),
    Amount(Amount),
}

/// Rule 601.2i: every condition and amount the card's text judges "as you
/// cast this spell" / "if you cast it" (`Condition::WhenCast`,
/// `Amount::WhenCast`), wherever it sits in its abilities: the spell's own
/// effects, modes or amounts, and the triggered and static abilities of
/// the permanent it becomes (addendum on an Aura's "when this enters"). They're found through the
/// text's serialized form, which reaches every nested part of the
/// vocabulary (the two enums share no variant name, so a value reads as
/// one or the other).
pub(crate) fn when_cast_parts(abilities: &[crate::ability::Ability]) -> Vec<WhenCast> {
    #[derive(Default)]
    struct Parts(Vec<WhenCast>);
    impl Parts {
        fn add(&mut self, part: WhenCast) {
            if !self.0.contains(&part) {
                self.0.push(part);
            }
        }
    }
    impl walk::Visitor for Parts {
        fn condition(&mut self, c: &mut Condition) -> bool {
            if let Condition::WhenCast(c) = c {
                self.add(WhenCast::Condition((**c).clone()));
                return false;
            }
            true
        }
        fn amount(&mut self, a: &mut Amount) -> bool {
            if let Amount::WhenCast(a) = a {
                self.add(WhenCast::Amount((**a).clone()));
                return false;
            }
            true
        }
    }
    let mut parts = Parts::default();
    abilities.to_vec().walk(&mut parts);
    parts.0
}

impl Condition {
    /// "Before the end step" (rule 513): this turn hasn't had an end step
    /// begin, nor reached its cleanup step without one.
    pub fn before_end_step() -> Condition {
        use crate::turn::Step;
        Condition::Not(Box::new(Condition::Any(vec![
            Condition::Happened {
                event: EventFilter::new(crate::event::EventKind::StepBegan)
                    .with(crate::event::EventPredicate::Step(Step::End)),
                window: Window::ThisTurn,
            },
            Condition::DuringStep(Step::Cleanup),
        ])))
    }
    /// Pack tactics: "if you attacked with creatures with total power `n`
    /// or greater this combat" (rules 207.2c, 508.1: each attacker's power
    /// as it was declared, in this combat's attacks).
    pub fn completed_dungeon(which: Option<crate::card::OracleId>) -> Condition {
        Condition::CompletedDungeon(which)
    }
    /// "If you attacked with `n` or more creatures this turn" (rule 508.1):
    /// in whichever of its combats, each creature once.
    pub fn attacked_with_creatures_this_turn(n: i32) -> Condition {
        Condition::AmountAtLeast {
            amount: Amount::CountDistinct {
                event: EventFilter::attacked(crate::ability::Who::You),
                window: Window::ThisTurn,
                role: crate::target::EventRole::Object,
            },
            n,
        }
    }
    /// Pack tactics, as above.
    pub fn attacked_with_total_power(n: i32) -> Condition {
        Condition::AmountAtLeast {
            amount: Amount::AttackersTotalPower {
                event: EventFilter::attacked(crate::ability::Who::You),
                window: Window::ThisCombat,
            },
            n,
        }
    }
    /// "If this permanent is on the battlefield": whether the source is
    /// on the battlefield now (rule 400.7: once it has left, even for a
    /// moment, it's a new object, so this is false). Unlike `Matches` on
    /// `Objects::This`, which judges an object that left by its last
    /// known information (rule 608.2h: "if it was attacking"), this asks
    /// about the present only.
    pub fn this_on_battlefield() -> Condition {
        Condition::AmountAtLeast {
            amount: Amount::Aggregate {
                over: Objects::Matching(ObjectFilter::permanent().this()),
                what: Aggregate::Count,
            },
            n: 1,
        }
    }
    /// "As long as this card is in your graveyard" (rule 113.6b: an
    /// ability that says it works in its owner's graveyard; with it, a
    /// static ability works there, `StaticAbility::Conditional`).
    pub fn this_card_in_your_graveyard() -> Condition {
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::card_in_graveyard().you_own(),
        }
    }
    /// Rule 113.6b: whether this condition says its source is in a
    /// graveyard ("as long as this card is in your graveyard"), so a static
    /// ability under it works there.
    pub(crate) fn says_this_in_graveyard(&self) -> bool {
        match self {
            Condition::Matches {
                what: Objects::This,
                filter,
            } => filter.zone == crate::target::FilterZone::Graveyard,
            Condition::All(cs) => cs.iter().any(Condition::says_this_in_graveyard),
            _ => false,
        }
    }
    /// "If this card is in the command zone" (rule 113.6b).
    pub fn this_in_command_zone() -> Condition {
        Condition::ThisIsIn(vec![crate::target::FilterZone::Command])
    }
    /// "[This] is in the command zone or on the battlefield" (rule 113.6b:
    /// eminence): with it, a static ability works in both
    /// (`StaticAbility::Conditional`).
    pub fn this_in_command_zone_or_on_battlefield() -> Condition {
        use crate::target::FilterZone::{Battlefield, Command};
        Condition::ThisIsIn(vec![Command, Battlefield])
    }
    /// Rule 113.6b: whether this condition says its source is (or may be) in
    /// the command zone, so a static ability under it works there.
    pub(crate) fn says_this_in_command_zone(&self) -> bool {
        match self {
            Condition::ThisIsIn(zones) => zones.contains(&crate::target::FilterZone::Command),
            Condition::All(cs) | Condition::Any(cs) => {
                cs.iter().any(Condition::says_this_in_command_zone)
            }
            _ => false,
        }
    }
    /// "As long as [this] isn't on the battlefield" (rule 113.6b: written
    /// with `Ability::while_not_on_the_battlefield`).
    pub fn this_isnt_on_the_battlefield() -> Condition {
        // Where it is now: `Matches` would judge one that just died as it
        // last was on the battlefield (608.2h).
        Condition::Not(Box::new(Condition::AmountAtLeast {
            amount: Amount::Aggregate {
                over: Objects::Matching(ObjectFilter::permanent().this()),
                what: Aggregate::Count,
            },
            n: 1,
        }))
    }
    /// "As long as this spell is on the stack" (rule 113.6g: an ability of a
    /// spell that says it works on the stack; with it, a static ability
    /// works there, `StaticAbility::Conditional`).
    pub fn this_spell_on_the_stack() -> Condition {
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::spell(),
        }
    }
    /// Rule 113.6g: whether this condition says its source is on the stack,
    /// so a static ability under it works there.
    pub(crate) fn says_this_on_the_stack(&self) -> bool {
        match self {
            Condition::Matches {
                what: Objects::This,
                filter,
            } => filter.zone == crate::target::FilterZone::Stack,
            Condition::All(cs) => cs.iter().any(Condition::says_this_on_the_stack),
            _ => false,
        }
    }
    /// Rule 601.3: whether this condition limits a play permission to once
    /// each turn (`PermissionUnusedThisTurn`, alone or among others): such a
    /// permission is used up when a card is played by it, an unlimited one
    /// of the same permanent isn't.
    pub(crate) fn once_each_turn(&self) -> bool {
        match self {
            Condition::PermissionUnusedThisTurn => true,
            Condition::All(cs) => cs.iter().any(Condition::once_each_turn),
            _ => false,
        }
    }

    /// This condition without its `PermissionUnusedThisTurn` part (`None`
    /// when nothing else is left): for a permission whose "once" is kept by
    /// ending it as it's used (rule 601.3).
    pub(crate) fn without_permission_unused(&self) -> Option<Condition> {
        match self {
            Condition::PermissionUnusedThisTurn => None,
            Condition::All(cs) => {
                let rest: Vec<Condition> = cs
                    .iter()
                    .filter_map(Condition::without_permission_unused)
                    .collect();
                (!rest.is_empty()).then_some(Condition::All(rest))
            }
            c => Some(c.clone()),
        }
    }

    /// An event matching `event` happened this turn.
    pub fn happened_this_turn(event: EventFilter) -> Condition {
        Condition::Happened {
            event,
            window: Window::ThisTurn,
        }
    }
    /// Rule 500.7: "if you've begun an extra turn this game" (an extra
    /// turn that was skipped never began, 614.10).
    pub fn began_extra_turn_this_game() -> Condition {
        Condition::Happened {
            event: EventFilter::new(crate::event::EventKind::TurnBegan)
                .by(crate::ability::Who::You)
                .with(crate::event::EventPredicate::ExtraTurn),
            window: Window::ThisGame,
        }
    }
    /// "[It's] your first upkeep" (rule 503.1) as that step has begun: no
    /// other upkeep step of yours has this game. One that was skipped
    /// (614.10) never began.
    pub fn your_first_upkeep() -> Condition {
        Condition::AmountEquals {
            amount: Amount::CountEvents {
                event: EventFilter::new(crate::event::EventKind::StepBegan)
                    .with(crate::event::EventPredicate::Step(
                        crate::turn::Step::Upkeep,
                    ))
                    .by(crate::ability::Who::You),
                window: Window::ThisGame,
            },
            n: 1,
        }
    }
    /// Rule 700.11: "if you descended this turn": a permanent card was put
    /// into your graveyard from anywhere this turn.
    pub fn descended_this_turn() -> Condition {
        Condition::happened_this_turn(EventFilter::descended(crate::ability::Who::You))
    }
    /// Raid: "if you attacked this turn" (rule 508.1).
    pub fn you_attacked_this_turn() -> Condition {
        Condition::happened_this_turn(EventFilter::attacked(crate::ability::Who::You))
    }
    /// Morbid: "if a creature died this turn" (rule 700.4).
    pub fn creature_died_this_turn() -> Condition {
        Condition::happened_this_turn(EventFilter::dies(ObjectFilter::creature()))
    }
    /// "If an opponent lost life this turn" (rule 119.3).
    pub fn opponent_lost_life_this_turn() -> Condition {
        Condition::happened_this_turn(EventFilter::life_lost(crate::ability::Who::Opponent))
    }
    /// "If you've scried this turn" (rule 701.22d: a scry is complete even
    /// if some or all of it was impossible; scry 0 is no scry, 701.22b).
    pub fn you_scried_this_turn() -> Condition {
        Condition::happened_this_turn(EventFilter::scried(crate::ability::Who::You))
    }
    /// "If you've surveilled this turn" (rules 701.25c-d, likewise).
    pub fn you_surveilled_this_turn() -> Condition {
        Condition::happened_this_turn(EventFilter::surveilled(crate::ability::Who::You))
    }
    /// "If an opponent was dealt noncombat damage [this turn / last turn]"
    /// (rule 120.2b: damage dealt by a spell or ability).
    pub fn opponent_dealt_noncombat_damage(window: Window) -> Condition {
        Condition::Happened {
            event: EventFilter::player_dealt_damage(crate::ability::Who::Opponent, Some(false)),
            window,
        }
    }
    /// "If you've activated a loyalty ability this turn" (rule 606.2).
    pub fn you_activated_loyalty_ability_this_turn() -> Condition {
        Condition::happened_this_turn(
            EventFilter::new(EventKind::AbilityActivated)
                .by(crate::ability::Who::You)
                .with(EventPredicate::LoyaltyAbility),
        )
    }
}
