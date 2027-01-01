//! Effects put together from their parts, for card definitions.

use super::{
    AdditionalStep, Aggregate, Amount, CardDestination, CardSource, CharacteristicChanges,
    Condition, CopyStage, CopyTargets, DamageShield, DamageTo, Effect, EntersAttachedTo,
    ForAsLongAs, LibraryPosition, ManaProduce, NumberGuess, Objects, OfferedCost, PlayerRef,
    PlayerToEnchant, ResolutionCost, RestDestination, SkipCombatPhase, TextWordKind,
};
use crate::ability::Keyword;
use crate::card::{CardDefinition, CardType};
use crate::event::{EventFilter, EventKind, EventPredicate, Window};
use crate::mana::ManaType;
use crate::name::Name;
use crate::object::CounterKind;
use crate::target::{FilterZone, ObjectFilter, Predicate};

impl Effect {
    /// The mana this effect adds, if it adds any: the effect itself or the
    /// first instruction of a sequence that does ("Add one mana of any
    /// color. Draw a card.").
    pub fn mana_produced(&self) -> Option<&ManaProduce> {
        match self {
            Effect::ProduceMana { mana, .. } => Some(mana),
            Effect::Sequence(effects) => effects.iter().find_map(Effect::mana_produced),
            // "That player adds ..." (rule 106.4).
            Effect::ForEachPlayer { effect, .. } => effect.mana_produced(),
            // "Add ... unless any player pays ..." (rule 118.12a).
            Effect::AnyPlayerMayPay {
                then, otherwise, ..
            } => then.iter().chain(otherwise).find_map(|e| e.mana_produced()),
            _ => None,
        }
    }

    /// "Copy that spell for each other permanent or player it could
    /// target" (rule 707.10d): the spell is the target at `target`.
    pub fn copy_spell_for_each_other_target(target: impl Into<Objects>) -> Effect {
        Effect::CopySpellForEachOtherTarget {
            target: target.into(),
            among: None,
            copier: PlayerRef::Controller,
            stage: CopyStage::Begins,
        }
    }

    /// "Copy that ability for each other permanent or player it could
    /// target" (rule 707.10d), of the activated or triggered ability on the
    /// stack `ability` is (as `Objects::Triggering`, the one that targeted
    /// this).
    pub fn copy_ability_for_each_other_target(ability: impl Into<Objects>) -> Effect {
        Effect::copy_spell_for_each_other_target(ability)
    }

    /// On `copy_spell_for_each_other_target`: only for each other object
    /// matching `filter` (rule 707.10d: "for each other creature they
    /// control that the spell could target").
    pub fn among(mut self, filter: ObjectFilter) -> Effect {
        if let Effect::CopySpellForEachOtherTarget { among, .. } = &mut self {
            *among = Some(filter);
        }
        self
    }

    /// On `copy_spell_for_each_other_target`: `player` copies the spell and
    /// controls the copies (rule 707.10c: "that player copies that spell").
    pub fn copied_by(mut self, player: PlayerRef) -> Effect {
        if let Effect::CopySpellForEachOtherTarget { copier, .. } = &mut self {
            *copier = player;
        }
        self
    }

    /// Names what this instruction does, for later text to refer to:
    /// `Objects::Called(name)` is what it moved, created, chose or damaged
    /// ("that creature"), `Amount::Called(name)` how many or how much ("that
    /// many").
    pub fn named(self, name: impl Into<Name>) -> Effect {
        Effect::Sequence(vec![Effect::StartNaming, self, Effect::Name(name.into())])
    }

    /// Names what this instruction does with what already has that name, for
    /// several choices acted on together ("choose a creature, an artifact,
    /// and a land, then sacrifice them").
    pub fn joining(self, name: impl Into<Name>) -> Effect {
        Effect::Sequence(vec![
            Effect::StartNaming,
            self,
            Effect::JoinName(name.into()),
        ])
    }

    /// Gives the objects `what` denotes now that name, for later text to
    /// refer to ("those creatures", rule 608.2c), when no instruction moved
    /// or chose them.
    pub fn call(name: impl Into<Name>, what: Objects) -> Effect {
        Effect::Call {
            name: name.into(),
            what,
        }
    }

    /// Gives `amount`, as it is now, that name (`Effect::CallAmount`).
    pub fn call_amount(name: impl Into<Name>, amount: Amount) -> Effect {
        Effect::CallAmount {
            name: name.into(),
            amount,
        }
    }

    pub fn seq(effects: Vec<Effect>) -> Effect {
        Effect::Sequence(effects)
    }

    /// This, as an option of a choice, in the card's words for it (rule
    /// 608.2d: "Land", "Nonland").
    pub fn worded(self, text: &str) -> Effect {
        Effect::Worded {
            text: text.to_string(),
            effect: Box::new(self),
        }
    }

    /// "Sacrifice [these]" (rule 701.21a): the controller of the spell or
    /// ability sacrifices the ones they control.
    pub fn sacrifice(what: Objects) -> Effect {
        Effect::Sacrifice {
            what,
            player: Some(PlayerRef::Controller),
        }
    }

    /// "[Player] sacrifices [these]" (rule 701.21a): each player `player`
    /// denotes sacrifices the ones they control.
    pub fn sacrifice_by(what: Objects, player: PlayerRef) -> Effect {
        Effect::Sacrifice {
            what,
            player: Some(player),
        }
    }

    /// "Its controller sacrifices it" (rule 701.21a): each is sacrificed by
    /// whoever controls it.
    pub fn its_controller_sacrifices(what: Objects) -> Effect {
        Effect::Sacrifice { what, player: None }
    }

    /// "For each [permanent matching `filter`], its controller sacrifices
    /// it unless they pay `life` life": starting with the active player,
    /// each player chooses which of theirs to pay for (rule 101.4), as many
    /// as their life pays for (119.4: paying life needs that much; any
    /// number when it's 0); then each pays that life for those (119.4:
    /// paying life is losing it) and the others are sacrificed at the
    /// same time (701.21a). `life` is evaluated as each part runs.
    pub fn sacrifice_each_unless_pay_life(filter: ObjectFilter, life: Amount) -> Effect {
        let theirs = filter.clone().controlled_by_that_player();
        let affordable = Amount::IfElse {
            condition: Box::new(Condition::AmountAtLeast {
                amount: life.clone(),
                n: 1,
            }),
            then: Box::new(Amount::Quotient {
                of: Box::new(Amount::LifeOf(PlayerRef::ThatPlayer)),
                by: Box::new(life.clone()),
                round_up: false,
            }),
            otherwise: Box::new(Amount::Fixed(i32::MAX)),
        };
        let paid_for = Amount::Aggregate {
            over: Objects::Matching(theirs.clone().among(Objects::named("paid for"))),
            what: Aggregate::Count,
        };
        Effect::seq(vec![
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::ChooseObjects {
                    chooser: PlayerRef::ThatPlayer,
                    filter: theirs,
                    count: affordable,
                    add_to_chosen: true,
                    per_type: false,
                    up_to: true,
                    together: vec![],
                }),
            }
            .named("paid for"),
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::LoseLife {
                    player: PlayerRef::ThatPlayer,
                    amount: Amount::Product(Box::new(life), Box::new(paid_for)),
                }),
            },
            Effect::its_controller_sacrifices(Objects::Matching(
                filter.other_than(Objects::named("paid for")),
            )),
        ])
    }

    /// "Copy target spell. You may choose new targets for the copy" (rules
    /// 707.10, 707.10c), once; `.times(..)` and `.copy_except(..)` adjust it.
    pub fn copy_spell(target: impl Into<Objects>) -> Effect {
        Effect::copy_spells(target.into())
    }

    /// "Copy each of those spells. You may choose new targets for the
    /// copies" (rules 707.10, 707.10c): each spell `spells` denotes, once;
    /// `.times(..)` and `.copy_except(..)` adjust it.
    pub fn copy_spells(spells: Objects) -> Effect {
        Effect::CopySpell {
            spells,
            count: Amount::Fixed(1),
            except: Default::default(),
            copy_targets: CopyTargets::MayChooseNew,
            copier: PlayerRef::Controller,
            stage: CopyStage::Begins,
        }
    }

    /// "Change the target of target spell" (rule 115.7a).
    pub fn change_target(target: usize) -> Effect {
        Effect::ChangeTargetOfTarget {
            target,
            new_target: None,
        }
    }

    /// "Change the target of target spell. The new target must be
    /// [something]" (rule 115.7a).
    pub fn change_target_to(target: usize, new: crate::target::TargetFilter) -> Effect {
        Effect::ChangeTargetOfTarget {
            target,
            new_target: Some(Box::new(new)),
        }
    }

    /// "Then [player] may [pay cost]. If the player does, they may copy
    /// this spell and may choose a new target for that copy" (rules 118.12,
    /// 707.10c).
    pub fn may_pay_to_copy_this_spell(player: PlayerRef, cost: ResolutionCost) -> Effect {
        Effect::PayOrElse {
            payer: player,
            cost,
            then: Some(Box::new(Effect::may_copy_this_spell(player))),
            otherwise: None,
        }
    }
    /// "[Player] guesses whether [so]" (rule 608.2d), then `wrong` if they
    /// guessed wrong, else `right`.
    pub fn guesses(player: PlayerRef, so: Condition, wrong: Effect, right: Effect) -> Effect {
        Self::guesses_about(player, None, so, wrong, right)
    }

    /// "[Player] guesses whether [the first object `what` denotes] is
    /// [kind]" (rule 608.2d), then `wrong` or `right`; with no such object
    /// they guessed wrong.
    pub fn guesses_kind(
        player: PlayerRef,
        what: Objects,
        kind: ObjectFilter,
        wrong: Effect,
        right: Effect,
    ) -> Effect {
        let exists = Condition::Matches {
            what: what.clone(),
            filter: ObjectFilter::in_zone(crate::target::FilterZone::Any),
        };
        let right = Effect::if_else(exists, right, wrong.clone());
        let so = Condition::Matches {
            what,
            filter: kind.clone(),
        };
        Self::guesses_about(player, Some(Box::new(kind)), so, wrong, right)
    }

    fn guesses_about(
        player: PlayerRef,
        about: Option<Box<ObjectFilter>>,
        so: Condition,
        wrong: Effect,
        right: Effect,
    ) -> Effect {
        let guess = |yes, then: &Effect, otherwise: &Effect| Effect::Guess {
            yes,
            about: about.clone(),
            then: Box::new(Effect::if_else(so.clone(), then.clone(), otherwise.clone())),
        };
        Effect::ChosenBy {
            chooser: player,
            effect: Box::new(Effect::ChoiceOf(vec![
                guess(true, &right, &wrong),
                guess(false, &wrong, &right),
            ])),
        }
    }

    /// "Each [player] secretly chooses a number", `min` or more. "Then those
    /// numbers are revealed" (rules 608.2d, 101.4).
    pub fn secretly_choose_numbers(players: PlayerRef, min: u32) -> Effect {
        Effect::SecretlyChooseNumbers {
            players,
            min,
            max: None,
            not_chosen_before: false,
            guess: None,
            asked: 0,
        }
    }

    /// "Secretly choose a number between `min` and `max` that hasn't been
    /// chosen. If you do, [player] guesses which number you chose, then you
    /// reveal the number you chose" (rules 608.2d, 607.2d), then `wrong` if
    /// they guessed wrong, else `right`.
    pub fn guess_a_secret_number(
        (min, max): (u32, u32),
        by: PlayerRef,
        wrong: Effect,
        right: Effect,
    ) -> Effect {
        Effect::SecretlyChooseNumbers {
            players: PlayerRef::Controller,
            min,
            max: Some(Amount::Fixed(max as i32)),
            not_chosen_before: true,
            guess: Some(Box::new(NumberGuess { by, right, wrong })),
            asked: 0,
        }
    }

    /// "Each [player] may [do this]" (`choice` an `Optional`) or "each
    /// [player] chooses [A] or [B]" (a `ChoiceOf`), rule 101.4: each player,
    /// in turn order, makes the choice, knowing the earlier ones (101.4b);
    /// only once all have chosen is anything done, for each of them with
    /// `PlayerRef::ThatPlayer` bound. So a player who may draw a card doesn't
    /// see it before the others decide.
    pub fn each_chooses(players: PlayerRef, choice: Effect) -> Effect {
        let later = |e: Effect| Effect::OnceAllHaveChosen(Box::new(e));
        let choice = match choice {
            Effect::Optional { effect } => Effect::Optional {
                effect: Box::new(later(*effect)),
            },
            Effect::ChoiceOf(options) => Effect::ChoiceOf(options.into_iter().map(later).collect()),
            other => later(other),
        };
        Effect::seq(vec![
            Effect::ForEachPlayer {
                players,
                effect: Box::new(Effect::ChosenBy {
                    chooser: PlayerRef::ThatPlayer,
                    effect: Box::new(choice),
                }),
            },
            Effect::WhatTheyChose(vec![]),
        ])
    }

    /// "[Player] may copy this spell and may choose a new target for that
    /// copy" (rules 608.2d, 707.10c).
    pub fn may_copy_this_spell(player: PlayerRef) -> Effect {
        Effect::ChosenBy {
            chooser: player,
            effect: Box::new(Effect::Optional {
                effect: Box::new(Effect::CopySpellBy {
                    spell: Objects::This,
                    copier: player,
                }),
            }),
        }
    }

    /// "Copy that spell" with nothing said about targets (rule 707.10): the
    /// copy keeps the original's targets.
    pub fn copy_spell_same_targets(target: impl Into<Objects>) -> Effect {
        Effect::CopySpell {
            spells: target.into(),
            count: Amount::Fixed(1),
            except: Default::default(),
            copy_targets: CopyTargets::Same,
            copier: PlayerRef::Controller,
            stage: CopyStage::Begins,
        }
    }

    /// "Copy that spell. The copy targets [object]" (rule 707.10e).
    pub fn copy_spell_targeting(target: impl Into<Objects>, to: Objects) -> Effect {
        Effect::CopySpell {
            spells: target.into(),
            count: Amount::Fixed(1),
            except: Default::default(),
            copy_targets: CopyTargets::Become(to),
            copier: PlayerRef::Controller,
            stage: CopyStage::Begins,
        }
    }

    /// This spell copy made `count` times ("copy it twice", "copy it X
    /// times"). Only for an `Effect::CopySpell`.
    pub fn times(self, count: impl Into<Amount>) -> Effect {
        match self {
            Effect::CopySpell {
                spells,
                except,
                copy_targets,
                copier,
                stage,
                ..
            } => Effect::CopySpell {
                spells,
                count: count.into(),
                except,
                copy_targets,
                copier,
                stage,
            },
            other => other,
        }
    }

    /// This spell copy with exceptions to its copiable values (rule
    /// 707.9b: "except the copy isn't legendary"). Only for an
    /// `Effect::CopySpell`.
    pub fn copy_except(self, except: crate::ability::CopyExceptions) -> Effect {
        match self {
            Effect::CopySpell {
                spells,
                count,
                copy_targets,
                copier,
                stage,
                ..
            } => Effect::CopySpell {
                spells,
                count,
                except,
                copy_targets,
                copier,
                stage,
            },
            other => other,
        }
    }
    /// "[Player] gets N poison counters" (rule 122.1f): a number, or an
    /// `Amount` computed as it resolves.
    pub fn poison_counters(player: PlayerRef, count: impl Into<Amount>) -> Effect {
        Effect::player_counters(player, CounterKind::poison(), count)
    }
    /// "[Player] gets N [kind] counters" (rules 122.1, 122.6).
    pub fn player_counters(
        player: PlayerRef,
        counter: CounterKind,
        count: impl Into<Amount>,
    ) -> Effect {
        Effect::PlayerCounters {
            player,
            counter,
            count: count.into(),
        }
    }
    /// "[Player] gets {E}{E}" (rule 107.14: energy counters, 122.1): a
    /// number, or an `Amount` computed as it resolves ("you get {E} for
    /// each ...", "that many {E}").
    pub fn energy(player: PlayerRef, count: impl Into<Amount>) -> Effect {
        Effect::player_counters(player, CounterKind::energy(), count)
    }
    /// "[Player] gets an experience counter" (rules 122.1, 122.6): a number,
    /// or an `Amount` computed as it resolves.
    pub fn experience(player: PlayerRef, count: impl Into<Amount>) -> Effect {
        Effect::player_counters(player, CounterKind::experience(), count)
    }
    /// "[Player] pays {E}{E}" as an effect, not a cost (rule 107.14:
    /// removing that many energy counters; a player can't pay more than
    /// they have, so check that they have enough first, 118.3: "pay {E}{E}.
    /// If you can't, ..." is `Effect::if_else` on
    /// `Amount::energy(..)`). Its number (`Amount::named`) is how many were paid.
    pub fn pay_energy(player: PlayerRef, count: impl Into<Amount>) -> Effect {
        Effect::RemovePlayerCounters {
            player,
            counter: CounterKind::energy(),
            count: count.into(),
        }
    }
    /// "For each player, choose friend or foe. Each friend [`friend`]. Each
    /// foe [`foe`]" (rules 608.2c-d): the friends perform their actions
    /// before the foes. Each effect is written for its players
    /// (`PlayerRef::EachFriend`, `PlayerRef::EachFoe`).
    pub fn friend_or_foe(friend: Effect, foe: Effect) -> Effect {
        Effect::seq(vec![Effect::ChooseFriendOrFoe { asked: 0 }, friend, foe])
    }
    pub fn when(condition: Condition, then: Effect) -> Effect {
        Effect::If {
            condition,
            then: Box::new(then),
            otherwise: None,
        }
    }
    /// "You may tap N untapped [filter] you control. If you do, [then]"
    /// (rules 118.12, 701.26a: a cost paid as it resolves): its controller
    /// chooses whether to pay, then which N to tap; 118.3: with fewer than N
    /// such permanents it can't be paid, so nothing is asked and `then`
    /// doesn't happen.
    pub fn if_you_tap(filter: ObjectFilter, count: u32, then: Effect) -> Effect {
        let untapped = filter.you_control().tapped(false);
        Effect::when(
            Condition::AmountAtLeast {
                amount: Amount::Aggregate {
                    over: Objects::Matching(untapped.clone()),
                    what: Aggregate::Count,
                },
                n: count.min(i32::MAX as u32) as i32,
            },
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::ChooseObjects {
                        chooser: PlayerRef::Controller,
                        filter: untapped,
                        count: Amount::Fixed(count.min(i32::MAX as u32) as i32),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: false,
                        together: vec![],
                    }
                    .named("to tap"),
                    Effect::Tap(Objects::named("to tap")),
                    then,
                ])),
            },
        )
    }
    /// "You may put N [filter cards] into [their owners'] graveyards. If you
    /// do, [then]" (rule 118.12: a cost paid as it resolves; "put a card an
    /// opponent owns from exile into that player's graveyard"): its
    /// controller chooses whether to, then which N; 118.3: with fewer than
    /// N such cards it can't be paid, so nothing is asked and `then`
    /// doesn't happen.
    pub fn if_you_put_into_graveyard(filter: ObjectFilter, count: u32, then: Effect) -> Effect {
        let n = count.min(i32::MAX as u32) as i32;
        Effect::when(
            Condition::AmountAtLeast {
                amount: Amount::Aggregate {
                    over: Objects::Matching(filter.clone()),
                    what: Aggregate::Count,
                },
                n,
            },
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::choose_objects(PlayerRef::Controller, filter, count).named("processed"),
                    Effect::PutIntoGraveyard(Objects::named("processed")),
                    then,
                ])),
            },
        )
    }
    pub fn if_else(condition: Condition, then: Effect, otherwise: Effect) -> Effect {
        Effect::If {
            condition,
            then: Box::new(then),
            otherwise: Some(Box::new(otherwise)),
        }
    }
    /// "Choose [A], [B], or [C]" (creature types, rules 608.2d / 607.2d).
    pub fn choose_creature_type_among(among: &[&str]) -> Effect {
        Effect::ChooseCreatureTypeAmong {
            among: among.iter().map(|t| t.to_string()).collect(),
            secretly: false,
        }
    }
    /// "Choose a creature type other than [A]" (rules 608.2d / 607.2d).
    pub fn choose_creature_type_other_than(types: &[&str]) -> Effect {
        Effect::ChooseCreatureTypeOtherThan(types.iter().map(|t| t.to_string()).collect())
    }
    /// "Secretly choose [A], [B], or [C]" (creature types, rules 608.2d /
    /// 607.2d): hidden from the other players until revealed (701.20a).
    pub fn choose_creature_type_secretly(among: &[&str]) -> Effect {
        Effect::ChooseCreatureTypeAmong {
            among: among.iter().map(|t| t.to_string()).collect(),
            secretly: true,
        }
    }
    /// The source deals `amount` damage to the target at `target`.
    /// "Counter all [filter] spells and all abilities [who] control[s]"
    /// (rule 701.6a); `None` counters none of that kind.
    pub fn counter_all(
        spells: Option<ObjectFilter>,
        abilities: Option<crate::ability::Who>,
    ) -> Effect {
        Effect::CounterAll {
            spells,
            abilities,
            unless_pays: None,
        }
    }

    /// "... counter it unless its controller pays [cost]" (rule 118.12) on
    /// a `CounterAll`. Any other effect is a card-writing mistake (it would
    /// silently never ask): write it as `Effect::PayOrElse`.
    pub fn unless_pays(mut self, cost: ResolutionCost) -> Effect {
        match &mut self {
            Effect::CounterAll { unless_pays, .. } => *unless_pays = Some(cost),
            other => panic!("Effect::unless_pays applies to CounterAll only, not {other:?}"),
        }
        self
    }

    pub fn damage(amount: i32, to: impl Into<DamageTo>) -> Effect {
        Effect::DealDamage {
            from: Objects::This,
            to: to.into(),
            amount: Amount::Fixed(amount),
        }
    }
    /// "You may reveal a [filter] card you own from outside the game and
    /// put it into your hand" (rule 400.11b).
    pub fn from_outside_game_to_hand(filter: ObjectFilter) -> Effect {
        Effect::FromOutsideGame {
            filter,
            to: CardDestination::Hand,
            or_choose: None,
            count: 1,
        }
    }
    /// "Up to N cards you own from outside the game" (rule 400.11b), on a
    /// `FromOutsideGame`.
    pub fn up_to_cards(mut self, n: u32) -> Effect {
        if let Effect::FromOutsideGame { count, .. } = &mut self {
            *count = n;
        }
        self
    }
    /// "... or choose a [filter] card" (rules 400.11b, 406.3: "a face-up
    /// artifact card you own in exile"), on a `FromOutsideGame`: the
    /// objects matching `filter` may be chosen instead.
    pub fn or_choose(mut self, filter: ObjectFilter) -> Effect {
        if let Effect::FromOutsideGame { or_choose, .. } = &mut self {
            *or_choose = Some(filter);
        }
        self
    }
    /// "You may put a [filter] card you own from outside the game on top
    /// of your library" (rule 400.11b).
    pub fn from_outside_game_to_library_top(filter: ObjectFilter) -> Effect {
        Effect::FromOutsideGame {
            filter,
            to: CardDestination::TopOfLibrary,
            or_choose: None,
            count: 1,
        }
    }
    pub fn draw(count: i32) -> Effect {
        Effect::DrawCards {
            player: PlayerRef::Controller,
            count: Amount::Fixed(count),
        }
    }
    pub fn gain_life(amount: i32) -> Effect {
        Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::Fixed(amount),
        }
    }
    /// The target creature gets +P/+T until end of turn.
    pub fn pump(what: impl Into<Objects>, power: i32, toughness: i32) -> Effect {
        Effect::Pump {
            what: what.into(),
            power: Amount::Fixed(power),
            toughness: Amount::Fixed(toughness),
        }
    }
    /// "Put [these Aura cards] onto the battlefield attached to [player]"
    /// (rules 303.4f, 702.5d).
    pub fn put_onto_battlefield_attached_to_player(what: Objects, player: PlayerRef) -> Effect {
        Effect::PutOntoBattlefieldAttachedToPlayer { what, player }
    }
    /// "Attach [this Aura] to a player" (rule 303.4j).
    pub fn attach_to_a_player(what: Objects) -> Effect {
        Effect::AttachToPlayer(PlayerToEnchant {
            what,
            to: crate::ability::Who::Any,
            another: false,
            at_random: false,
        })
    }
    /// "Attach [this Aura] to one of your opponents" (rule 303.4j).
    pub fn attach_to_an_opponent(what: Objects) -> Effect {
        Effect::AttachToPlayer(PlayerToEnchant {
            what,
            to: crate::ability::Who::Opponent,
            another: false,
            at_random: false,
        })
    }
    /// "Attach [this Aura] to another one of your opponents chosen at
    /// random" (rule 303.4j).
    pub fn attach_to_another_random_opponent(what: Objects) -> Effect {
        Effect::AttachToPlayer(PlayerToEnchant {
            what,
            to: crate::ability::Who::Opponent,
            another: true,
            at_random: true,
        })
    }
    /// "Put [these cards] onto the battlefield" / "return [this card] to
    /// the battlefield" under the controller's control.
    pub fn put_onto_battlefield(what: Objects) -> Effect {
        Effect::PutOntoBattlefield {
            what,
            owner_controls: false,
            tapped: false,
            counters: vec![],
            under: None,
            attached_to: None,
        }
    }
    /// "... with N [kind] counters on it" (rule 122.6a) on a
    /// `PutOntoBattlefield`; any other effect is unchanged.
    pub fn with_entry_counters(mut self, counter: CounterKind, amount: Amount) -> Effect {
        if let Effect::PutOntoBattlefield { counters, .. } = &mut self {
            counters.push((counter, amount));
        }
        self
    }
    /// "Exchange [player]'s [zone A] and [zone B]" (rules 701.12d,
    /// 701.12f): `Hand`, `Library` or `Graveyard`.
    pub fn exchange_zones(player: PlayerRef, a: FilterZone, b: FilterZone) -> Effect {
        Effect::ExchangeZones { player, a, b }
    }
    /// "[Player] [does it]" (rule 608.2c): `effect`, performed by that
    /// player (`Effect::PerformedBy`).
    pub fn performed_by(player: PlayerRef, effect: Effect) -> Effect {
        Effect::PerformedBy {
            player,
            effect: Box::new(effect),
        }
    }
    /// "Restart the game, leaving in exile [cards matching
    /// `leaving_in_exile`]. Then [`then`]" (rule 728,
    /// `Effect::RestartGame`).
    pub fn restart_game(leaving_in_exile: ObjectFilter, then: Effect) -> Effect {
        Effect::RestartGame {
            leaving_in_exile,
            then: Box::new(then),
        }
    }
    /// Rule 607.2a: the exiled `cards` are exiled with the object `with`
    /// denotes (`Effect::ExiledWith`).
    pub fn exiled_with(cards: Objects, with: Objects) -> Effect {
        Effect::ExiledWith { cards, with }
    }
    /// "This deals N damage to target [creature] `target`. Excess damage is
    /// dealt to [player] instead" (rules 120.4a, 120.10).
    pub fn damage_with_excess_to(amount: i32, target: usize, excess_to: PlayerRef) -> Effect {
        Effect::DealDamageWithExcessTo {
            from: Objects::This,
            to: Objects::Target(target),
            amount: Amount::Fixed(amount),
            excess_to,
        }
    }
    /// The source gets +P/+T until end of turn.
    pub fn pump_self(power: i32, toughness: i32) -> Effect {
        Effect::Pump {
            what: Objects::This,
            power: Amount::Fixed(power),
            toughness: Amount::Fixed(toughness),
        }
    }
    /// "Add {mana}."
    pub fn add_mana(mana: ManaType) -> Effect {
        Effect::produce(ManaProduce::Fixed(vec![mana]))
    }
    /// Plain mana production (no restriction, rider or persistence).
    pub fn produce(mana: ManaProduce) -> Effect {
        Effect::ProduceMana {
            mana,
            restriction: None,
            rider: None,
            persistent: false,
        }
    }
    /// "When you do, choose [up to] N —" (rules 603.12, 700.2d): a modal
    /// reflexive trigger with these modes (each its targets and effect).
    pub fn reflexive_modal(
        modes: Vec<(Vec<crate::target::TargetSpec>, Effect)>,
        choose: Amount,
        up_to: bool,
    ) -> Effect {
        Effect::ReflexiveModalTrigger {
            modes: modes
                .into_iter()
                .map(|(targets, effect)| crate::ability::SpellMode::new(targets, effect))
                .collect(),
            choose,
            up_to,
        }
    }

    pub fn create_tokens(token: CardDefinition, count: u32) -> Effect {
        Effect::create_tokens_for(PlayerRef::Controller, token, Amount::Fixed(count as i32))
    }

    /// "Create an [A] token, a [B] token, and a [C] token": all of them at
    /// once (`Effect::CreateTogether`).
    pub fn create_together(parts: Vec<Effect>) -> Effect {
        Effect::CreateTogether(parts)
    }

    /// The instruction and, if it's one that `named` or `joining` gave a
    /// name, the `Effect::Name` or `Effect::JoinName` after it.
    pub(crate) fn named_part(&self) -> (&Effect, Option<&Effect>) {
        if let Effect::Sequence(parts) = self
            && let [Effect::StartNaming, part, name] = &parts[..]
            && matches!(name, Effect::Name(_) | Effect::JoinName(_))
        {
            (part, Some(name))
        } else {
            (self, None)
        }
    }

    /// "[Player] creates `count` [token]s" (rules 111.2, 701.7).
    pub fn create_tokens_for(player: PlayerRef, token: CardDefinition, count: Amount) -> Effect {
        Effect::CreateTokens {
            player,
            token: Box::new(token),
            count,
            tapped: false,
            counters: vec![],
            attached_to: None,
        }
    }

    /// "Create [tokens] attached to [object]" (rules 303.4f, 303.7): on a
    /// `CreateTokens` or `CreateTokenCopies`, the tokens enter attached to
    /// each object `on` denotes (`count` for each); on a
    /// `put_onto_battlefield`, the cards enter attached to what `on` denotes
    /// (303.4f, 301.5c); on a `put_onto_battlefield_transformed`,
    /// "return it ... transformed ... attached to [object]" (303.4f, 712.11a);
    /// any other effect is unchanged.
    pub fn attached_to(mut self, on: Objects) -> Effect {
        match &mut self {
            Effect::CreateTokens { attached_to, .. }
            | Effect::PutOntoBattlefieldTransformedUnder { attached_to, .. } => {
                *attached_to = Some(EntersAttachedTo::Object(on))
            }
            Effect::CreateTokenCopies { attached_to, .. }
            | Effect::PutOntoBattlefield { attached_to, .. } => *attached_to = Some(on),
            _ => {}
        }
        self
    }

    /// The tokens this creates enter tapped (rule 110.5b): `tapped`.
    pub fn tokens_tapped(self) -> Effect {
        self.tapped()
    }

    /// The tokens this `CreateTokens` creates enter with `count` `counter`
    /// counters on them as well (rule 122.6a); any other effect is
    /// unchanged.
    pub fn entering_with_counters(mut self, counter: CounterKind, count: Amount) -> Effect {
        if let Effect::CreateTokens { counters, .. } = &mut self {
            counters.push((counter, count));
        }
        self
    }
    /// "Create `count` X/X [token]s, where X is `size`" (rule 111.4).
    pub fn sized_tokens(token: CardDefinition, count: Amount, size: Amount) -> Effect {
        Effect::sized_tokens_for(PlayerRef::Controller, token, count, size)
    }
    /// "[Player] creates `count` X/X [token]s" (rules 111.2, 111.4).
    pub fn sized_tokens_for(
        player: PlayerRef,
        token: CardDefinition,
        count: Amount,
        size: Amount,
    ) -> Effect {
        Effect::CreateSizedTokens {
            player,
            token: Box::new(token),
            count,
            size,
            toughness: None,
            of_chosen_color_and_type: false,
            tapped: false,
        }
    }
    /// "Create `count` `size`/`size` creature tokens of the chosen color and
    /// type" (rules 607.2d, 111.4).
    pub fn sized_tokens_of_chosen_color_and_type(count: Amount, size: Amount) -> Effect {
        let token = CardDefinition::creature_token("Token", &[], &[], 0, 0);
        match Effect::sized_tokens(token, count, size) {
            Effect::CreateSizedTokens {
                player,
                token,
                count,
                size,
                toughness,
                tapped,
                ..
            } => Effect::CreateSizedTokens {
                player,
                token,
                count,
                size,
                toughness,
                of_chosen_color_and_type: true,
                tapped,
            },
            _ => unreachable!(),
        }
    }
    /// "Create `count` [token]s whose power is `power` and toughness is
    /// `toughness`", both computed as the effect resolves (rules 111.4,
    /// 107.1b: either may be negative).
    pub fn sized_tokens_pt(
        token: CardDefinition,
        count: Amount,
        power: Amount,
        toughness: Amount,
    ) -> Effect {
        match Effect::sized_tokens(token, count, power) {
            Effect::CreateSizedTokens {
                player,
                token,
                count,
                size,
                of_chosen_color_and_type,
                tapped,
                ..
            } => Effect::CreateSizedTokens {
                player,
                token,
                count,
                size,
                toughness: Some(toughness),
                of_chosen_color_and_type,
                tapped,
            },
            _ => unreachable!(),
        }
    }
    /// "... tapped" (rule 110.5b: it enters tapped, so it never "becomes
    /// tapped"): on an effect creating tokens (`create_tokens`,
    /// `sized_tokens`, a token copy) or putting a card onto the battlefield
    /// transformed (`put_onto_battlefield_transformed`) or face down
    /// (`cloak`, `manifest`).
    pub fn tapped(mut self) -> Effect {
        match &mut self {
            Effect::CreateTokens { tapped, .. }
            | Effect::CreateSizedTokens { tapped, .. }
            | Effect::CreateTokenCopies { tapped, .. }
            | Effect::PutOntoBattlefieldTransformedUnder { tapped, .. }
            | Effect::PutOntoBattlefieldFaceDown { tapped, .. } => *tapped = true,
            other => panic!(
                "`tapped` follows an effect that creates tokens or puts a card onto the battlefield transformed or face down, not {other:?}"
            ),
        }
        self
    }
    /// "Choose a counter on [the target at `target`]. Put an additional
    /// counter of that kind on it" (rules 122.6, 608.2d).
    pub fn another_counter_of_chosen_kind(target: usize) -> Effect {
        Effect::AnotherCounterOfChosenKind {
            on: Objects::Target(target),
            or_remove: false,
            optional: false,
        }
    }
    /// "For each of [these], choose a counter on it. You may put an
    /// additional counter of that kind on it" (rules 122.6, 608.2d).
    pub fn may_put_another_counter_of_chosen_kind(on: Objects) -> Effect {
        Effect::AnotherCounterOfChosenKind {
            on,
            or_remove: false,
            optional: true,
        }
    }
    /// "... Remove that counter from it or put another of those counters
    /// on it" on an `AnotherCounterOfChosenKind`.
    pub fn or_remove_it(mut self) -> Effect {
        match &mut self {
            Effect::AnotherCounterOfChosenKind { or_remove, .. } => *or_remove = true,
            other => panic!("`or_remove_it` follows AnotherCounterOfChosenKind, not {other:?}"),
        }
        self
    }
    pub fn plus_one_counters_on_self(count: u32) -> Effect {
        Effect::PutCounters {
            on: Objects::This,
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(count as i32),
        }
    }
    /// These objects gain an ability until end of turn (613.1f).
    pub fn gain_ability(what: Objects, ability: crate::ability::Ability) -> Effect {
        Effect::Continuous {
            what,
            kind: crate::state::ContinuousEffectKind::GainAbility(Box::new(ability)),
            until_end_of_turn: true,
        }
    }
    /// "[These objects] gain protection from each of your opponents until end
    /// of turn" (rules 702.16i, 702.16k): one protection for each of them,
    /// from what that player controls. The opponents are the controller's as
    /// this resolves, whoever controls the objects later.
    pub fn gain_protection_from_each_opponent(what: Objects) -> Effect {
        Effect::ForEachPlayer {
            players: PlayerRef::EachOpponent,
            effect: Box::new(Effect::gain_ability(
                what,
                crate::ability::Ability::ProtectionFrom(
                    ObjectFilter::in_zone(crate::target::FilterZone::Any)
                        .controlled_by_that_player(),
                ),
            )),
        }
    }
    /// "Until end of turn, [these objects] lose '[ability]'" (rules 613.1f,
    /// 113.10b).
    pub fn lose_ability(what: Objects, ability: crate::ability::Ability) -> Effect {
        Effect::until_end_of_turn(
            what,
            crate::state::ContinuousEffectKind::Characteristics(CharacteristicChanges {
                lose_abilities: vec![ability],
                ..Default::default()
            }),
        )
    }
    /// "Until end of turn, [these objects] lose protection from [color]"
    /// (rules 613.1f, 702.16h).
    pub fn lose_protection_from(what: Objects, color: crate::mana::Color) -> Effect {
        Effect::until_end_of_turn(
            what,
            crate::state::ContinuousEffectKind::Characteristics(CharacteristicChanges {
                lose_protection_from: vec![color],
                ..Default::default()
            }),
        )
    }
    /// These objects gain a keyword until end of turn.
    pub fn gain_keyword(what: Objects, keyword: Keyword) -> Effect {
        Effect::gain_ability(what, crate::ability::Ability::Keyword(keyword))
    }
    /// A continuous effect until end of turn.
    /// "Change the text of [these objects] by replacing all instances of
    /// one [color word / basic land type] with another" (rules 612.1,
    /// 612.2), indefinitely (611.2a); `None`: "one color word with another
    /// or one basic land type with another".
    pub fn change_text_words(what: Objects, words: Option<TextWordKind>) -> Effect {
        Effect::ChangeTextWords {
            what,
            words,
            until_end_of_turn: false,
        }
    }
    /// "Change the text of [these objects] by replacing all instances of
    /// one [color word / basic land type] with another until end of turn"
    /// (rules 612.1, 611.2a); `None`: "one color word with another or one
    /// basic land type with another".
    pub fn change_text_until_end_of_turn(what: Objects, words: Option<TextWordKind>) -> Effect {
        Effect::ChangeTextWords {
            what,
            words,
            until_end_of_turn: true,
        }
    }
    /// "Change the text of [these objects] by replacing all instances of
    /// one creature type with [type]" (rules 612.1, 612.2a), indefinitely
    /// (611.2a).
    pub fn change_creature_type_text_to(what: Objects, to: &str) -> Effect {
        Effect::ChangeCreatureTypeText {
            what,
            not_to: vec![],
            to: Some(to.into()),
        }
    }
    pub fn until_end_of_turn(what: Objects, kind: crate::state::ContinuousEffectKind) -> Effect {
        Effect::Continuous {
            what,
            kind,
            until_end_of_turn: true,
        }
    }
    /// "[They] don't untap during [whose] next untap step" (rules 502.3,
    /// 611.2a): a "doesn't untap" restriction through that untap step;
    /// `whose` as for `ForAsLongAs::ThroughNextUntapStep` (`None`: "its
    /// controller's"). "Attacking creatures don't untap" are the ones
    /// attacking now, each held until its own next untap step.
    pub fn doesnt_untap_during_next_untap_step(what: Objects, whose: Option<PlayerRef>) -> Effect {
        if let Objects::Matching(_) = what {
            return Effect::seq(vec![
                Effect::Call {
                    name: "held".into(),
                    what,
                },
                Effect::doesnt_untap_during_next_untap_step(Objects::named("held"), whose),
            ]);
        }
        Effect::ForAsLongAs {
            condition: ForAsLongAs::ThroughNextUntapStep(whose),
            effect: Box::new(Effect::restrict(
                what,
                crate::ability::Restriction::DoesntUntap,
            )),
        }
    }
    /// "[They] don't untap during [whose] next `steps` untap steps" (rules
    /// 502.3, 611.2a); `whose` as for `doesnt_untap_during_next_untap_step`.
    pub fn doesnt_untap_during_next_untap_steps(
        what: Objects,
        whose: Option<PlayerRef>,
        steps: u32,
    ) -> Effect {
        Effect::ForAsLongAs {
            condition: ForAsLongAs::ThroughNextUntapSteps { whose, steps },
            effect: Box::new(Effect::restrict(
                what,
                crate::ability::Restriction::DoesntUntap,
            )),
        }
    }
    /// "[Object] doesn't untap during its controller's untap step for as
    /// long as [object] is [filter]" (rules 502.3, 611.2b), e.g. "for as
    /// long as this artifact remains tapped".
    pub fn doesnt_untap_for_as_long_as(
        what: Objects,
        while_object: Objects,
        is: crate::target::ObjectFilter,
    ) -> Effect {
        Effect::ForAsLongAs {
            condition: ForAsLongAs::Matches {
                what: while_object,
                filter: is,
            },
            effect: Box::new(Effect::restrict(
                what,
                crate::ability::Restriction::DoesntUntap,
            )),
        }
    }
    /// "The next time a [filter] source of your choice would deal damage to
    /// you this turn, prevent that damage" (rules 609.7, 615.8, 615.9),
    /// then `then` (615.5). The source is a permanent or a spell, chosen
    /// as the effect is created (609.7a); it must still have the stated
    /// quality when it would deal the damage, or nothing is prevented
    /// (609.7b, the shield's `recheck`).
    pub fn prevent_next_from_chosen_source(filter: ObjectFilter, then: Option<Effect>) -> Effect {
        let mut shield = DamageShield::to(DamageTo::Players(PlayerRef::Controller)).next_time();
        shield.then = then.map(Box::new);
        shield.from_chosen_source(filter)
    }
    /// "Prevent the next N damage that would be dealt to [the target at
    /// `target`] this turn" (rule 615.7), a permanent or a player.
    pub fn prevent_next_damage_to_target(target: impl Into<DamageTo>, amount: Amount) -> Effect {
        DamageShield::to(target.into()).next(amount).effect()
    }
    /// "Prevent all damage that would be dealt to [players] this turn".
    pub fn prevent_damage_to_players(players: PlayerRef) -> Effect {
        DamageShield::to(DamageTo::Players(players)).effect()
    }
    /// "[Chooser] chooses `count` [filter]" (rule 608.2d): exactly that
    /// many (all of them if fewer), the chosen objects becoming
    /// its result (`Objects::named`). `count` may be `u32::MAX` with `up_to` for
    /// "any number of".
    /// "You get an additional [step] after this step" (rules 500.9,
    /// 500.10a).
    pub fn additional_step(step: crate::turn::Step) -> Effect {
        Effect::additional_step_for(PlayerRef::Controller, step)
    }
    /// "[That player] gets an additional [step] after this step" (rules
    /// 500.9, 500.10a: only on their own turn).
    pub fn additional_step_for(player: PlayerRef, step: crate::turn::Step) -> Effect {
        Effect::AdditionalStep(AdditionalStep { step, player })
    }
    /// "[Player] skips their next combat phase" (rules 500.11, 614.10a).
    pub fn skip_next_combat_phase(player: PlayerRef) -> Effect {
        Effect::SkipNextCombatPhase(SkipCombatPhase {
            player,
            this_turn: false,
        })
    }
    /// "[Player] skips their next combat phase this turn" (rules 500.11,
    /// 611.2a): nothing if they have no more of them this turn.
    pub fn skip_next_combat_phase_this_turn(player: PlayerRef) -> Effect {
        Effect::SkipNextCombatPhase(SkipCombatPhase {
            player,
            this_turn: true,
        })
    }
    pub fn choose_objects(chooser: PlayerRef, filter: ObjectFilter, count: u32) -> Effect {
        Effect::ChooseObjects {
            chooser,
            filter,
            count: Amount::Fixed(count.min(i32::MAX as u32) as i32),
            add_to_chosen: false,
            per_type: false,
            up_to: false,
            together: vec![],
        }
    }
    /// "[Chooser] chooses any number of [filter]" (rule 608.2d), none
    /// included; the chosen objects become its result (`Objects::named`).
    pub fn choose_any_number(chooser: PlayerRef, filter: ObjectFilter) -> Effect {
        Effect::ChooseObjects {
            chooser,
            filter,
            count: Amount::Fixed(i32::MAX),
            add_to_chosen: false,
            per_type: false,
            up_to: true,
            together: vec![],
        }
    }
    /// "Separate [the cards] into two piles. [Chooser] chooses one of those
    /// piles. Put that pile [chosen] and the other [other]" (rules 700.3,
    /// 608.2d): the controller separates (or the player a surrounding
    /// `ChosenBy` names). `.face_down_pile()` adjusts it.
    pub fn separate_piles(
        from: CardSource,
        chooser: PlayerRef,
        chosen: CardDestination,
        other: CardDestination,
    ) -> Effect {
        Effect::SeparatePiles {
            from,
            chooser,
            chosen,
            other,
            face_down_pile: false,
            all_face_down: false,
            piles: 2,
            at_random: false,
            add_to_chosen: false,
            choose_later: false,
        }
    }
    /// On `separate_piles`: only separate; a later `Effect::ChoosePile` has
    /// one of the piles chosen (`Effect::SeparatePiles::choose_later`).
    pub fn pile_chosen_later(mut self) -> Effect {
        if let Effect::SeparatePiles { choose_later, .. } = &mut self {
            *choose_later = true;
        }
        self
    }
    /// "[Chooser] chooses [a land of each basic land type / one card of each
    /// color] from among [`from`]" (rule 608.2d): one object for each of
    /// `kinds` in turn, where there is one; an object of several kinds may
    /// be chosen for each of them. They all join its result (`Objects::named`) (so
    /// each player in turn can choose before anything happens, 101.4).
    pub fn choose_one_of_each(
        chooser: PlayerRef,
        from: ObjectFilter,
        kinds: Vec<ObjectFilter>,
    ) -> Effect {
        Effect::Sequence(
            kinds
                .into_iter()
                .map(|kind| Effect::ChooseObjects {
                    chooser,
                    filter: from
                        .clone()
                        .with(crate::target::Predicate::AnyOf(vec![kind.clone()])),
                    count: Amount::Fixed(1),
                    add_to_chosen: true,
                    per_type: false,
                    up_to: false,
                    // The words of the choice say which kind it is.
                    together: vec![crate::target::Together::EachMatchesADifferent(vec![kind])],
                })
                .collect(),
        )
    }
    /// On `separate_piles`: into `n` piles instead of two (rule 700.3).
    pub fn into_piles(mut self, n: u32) -> Effect {
        if let Effect::SeparatePiles { piles, .. } = &mut self {
            *piles = n.max(1);
        }
        self
    }
    /// On `separate_piles`: "chooses one of [the] piles at random" (each
    /// pile equally likely, empty ones included, rule 700.3d).
    pub fn pile_chosen_at_random(mut self) -> Effect {
        if let Effect::SeparatePiles { at_random, .. } = &mut self {
            *at_random = true;
        }
        self
    }
    /// On `separate_piles`: the chosen pile joins its result (`Objects::named`)
    /// ("each player separates ..., then each player sacrifices [their
    /// chosen pile]": rules 608.2e, 101.4).
    pub fn pile_added_to_chosen(mut self) -> Effect {
        if let Effect::SeparatePiles { add_to_chosen, .. } = &mut self {
            *add_to_chosen = true;
        }
        self
    }
    /// On `separate_piles`: "looks at [the cards] and separates them into two
    /// face-down piles" (rule 406.3).
    pub fn face_down_piles(mut self) -> Effect {
        if let Effect::SeparatePiles { all_face_down, .. } = &mut self {
            *all_face_down = true;
        }
        self
    }
    /// On `separate_piles`: "separate them into a face-down pile and a
    /// face-up pile" (rule 406.3).
    pub fn face_down_pile(mut self) -> Effect {
        if let Effect::SeparatePiles { face_down_pile, .. } = &mut self {
            *face_down_pile = true;
        }
        self
    }
    /// "Reveal the top [N] cards of your library" (rule 701.20a), which
    /// stay there (701.20b) for the instructions that follow.
    pub fn reveal_top(count: Amount) -> Effect {
        Effect::Reveal(Objects::TopOfLibrary {
            of: PlayerRef::Controller,
            count: Box::new(count),
        })
    }
    /// "Look at [player]'s hand" (rule 701.20e): the controller looks at
    /// the cards in the hand of the player `whose` denotes ("target
    /// player's": `ControllerFilter::TargetPlayer(0)`).
    pub fn look_at_hand(whose: crate::target::ControllerFilter) -> Effect {
        Effect::LookAt {
            what: Objects::Matching(ObjectFilter::card_in_hand().controlled_by(whose)),
            player: PlayerRef::Controller,
        }
    }
    /// "Flip [N] coins" (rule 705.2: only heads or tails matters); how many
    /// came up heads is its number.
    pub fn flip_coins(count: impl Into<Amount>) -> Effect {
        Effect::FlipCoins {
            count: count.into(),
            called: false,
        }
    }
    /// "Flip [N] coins. For each flip you win, ..." (rule 705.2: each is
    /// called); how many were won is its number.
    pub fn flip_and_call_coins(count: impl Into<Amount>) -> Effect {
        Effect::FlipCoins {
            count: count.into(),
            called: true,
        }
    }
    /// "Flip a coin until you lose a flip" (rule 705.2); how many were won
    /// is its number.
    pub fn flip_coins_until_lost(player: PlayerRef) -> Effect {
        Effect::FlipCoinsUntilLost {
            player,
            at_most: None,
        }
    }
    /// "Flip a coin for each [object]" (rule 705.2); the tails ones are
    /// its result (`Objects::named`).
    pub fn flip_coin_for_each(what: Objects) -> Effect {
        Effect::FlipCoinForEach(what)
    }
    /// "Flip a coin. If you win the flip, [won]. If you lose, [lost]"
    /// (rule 705.2).
    pub fn flip_coin(won: Option<Effect>, lost: Option<Effect>) -> Effect {
        Effect::FlipCoin {
            player: PlayerRef::Controller,
            won: won.map(Box::new),
            lost: lost.map(Box::new),
        }
    }
    /// "Reselect its target at random" (rule 115.7), for one with a single
    /// target.
    pub fn reselect_target_at_random(target: Objects) -> Effect {
        Effect::ReselectTargetAtRandom {
            target,
            every: false,
            not_objects: None,
            not_players: None,
        }
    }
    /// "Reselect the targets at random. The new targets can't be
    /// [`players`] or [`objects`]" (rule 115.7).
    pub fn reselect_targets_at_random_but(
        target: Objects,
        players: crate::target::ControllerFilter,
        objects: ObjectFilter,
    ) -> Effect {
        Effect::ReselectTargetAtRandom {
            target,
            every: true,
            not_objects: Some(objects),
            not_players: Some(players),
        }
    }
    /// "You may copy [the card]. If you do, you may cast the copy [without
    /// paying its mana cost]" (rules 707.12, 112.1b): `CastCopyOf`;
    /// `.costing_less(n)` reduces the copy's cost.
    pub fn cast_copy_of(what: Objects, free: bool) -> Effect {
        Effect::CastCopyOf {
            what,
            free,
            less: 0,
            cost: None,
        }
    }
    /// "That spell / that copy costs {N} less to cast" (rules 601.2f,
    /// 118.7a), on a `CastCopyOf` or `CastIfAble`; anything else is
    /// unchanged.
    pub fn costing_less(mut self, n: u32) -> Effect {
        if let Effect::CastCopyOf { less, .. } | Effect::CastIfAble { less, .. } = &mut self {
            *less = n;
        }
        self
    }
    /// "You may cast the copy by [costs] rather than paying its mana cost"
    /// (rule 118.9), on a `CastCopyOf`; anything else is unchanged.
    pub fn copy_cast_by(mut self, costs: Vec<crate::ability::Cost>) -> Effect {
        if let Effect::CastCopyOf { cost, .. } = &mut self {
            *cost = Some(OfferedCost::rather_than_mana_cost(costs));
        }
        self
    }
    /// "You may cast any number of spells from among [these cards]
    /// [without paying their mana costs]" (rule 608.2g): `CastAnyNumber`
    /// with no limit and no lands; `.cast_up_to(n)` / `.playing_lands()` change
    /// that.
    pub fn cast_any_number(what: Objects, free: bool) -> Effect {
        Effect::CastAnyNumber {
            what,
            free,
            max: None,
            play_lands: false,
            spells: None,
            max_total_mana_value: None,
            exiled_instead_of_graveyard: false,
        }
    }
    /// "If a spell cast this way would be put into your graveyard, exile it
    /// instead" (rules 614.1a, 400.7h), on a `CastIfAble` or
    /// `CastAnyNumber`; anything else is unchanged.
    pub fn exiled_instead_of_graveyard(mut self) -> Effect {
        if let Effect::CastIfAble {
            exiled_instead_of_graveyard,
            ..
        }
        | Effect::CastAnyNumber {
            exiled_instead_of_graveyard,
            ..
        } = &mut self
        {
            *exiled_instead_of_graveyard = true;
        }
        self
    }
    /// "You may cast up to N spells from among them" (rule 608.2g), on a
    /// `CastAnyNumber`; anything else is unchanged.
    pub fn cast_up_to(mut self, n: u32) -> Effect {
        if let Effect::CastAnyNumber { max, .. } = &mut self {
            *max = Some(n);
        }
        self
    }
    /// "[Instant and/or sorcery] spells" (rules 601.2b-c, 601.3: judged on
    /// the spell as proposed, 709.3, 712.9, 716.3), on a `CastIfAble` or
    /// `CastAnyNumber`: only spells matching `spells` may be cast by it;
    /// anything else is unchanged.
    pub fn casting_spells(mut self, filter: ObjectFilter) -> Effect {
        if let Effect::CastIfAble { spells, .. } | Effect::CastAnyNumber { spells, .. } = &mut self
        {
            *spells = Some(filter);
        }
        self
    }
    /// "With total mana value N or less" (rules 601.2b-c, 202.3: the spells
    /// as cast), on a `CastAnyNumber`; anything else is unchanged.
    pub fn total_mana_value_at_most(mut self, n: Amount) -> Effect {
        if let Effect::CastAnyNumber {
            max_total_mana_value,
            ..
        } = &mut self
        {
            *max_total_mana_value = Some(n);
        }
        self
    }
    /// "[You] may cast [it] [without paying its mana cost]" (rule 608.2g:
    /// cast while this resolves): `CastIfAble` for the controller,
    /// optional, with no other terms; `.casting_spells(..)` and
    /// `.cast_mana_value_at_most(..)` add them.
    pub fn may_cast(what: Objects, free: bool) -> Effect {
        Effect::CastIfAble {
            less: 0,
            what,
            player: PlayerRef::Controller,
            free,
            optional: true,
            exiled_instead_of_graveyard: false,
            cost: None,
            any_mana: false,
            transformed: false,
            face_down: false,
            spell_max_mana_value: None,
            spells: None,
        }
    }
    /// [`Effect::OneByOne`]: `doing` with each of `what`.
    pub fn one_by_one(what: Objects, doing: Effect) -> Effect {
        Effect::OneByOne {
            what,
            doing: Box::new(doing),
            chosen: false,
        }
    }

    /// "You may play the exiled card without paying its mana cost" (each of
    /// them, rule 607.3): a land is played as the land play, if able, and
    /// anything else cast (406.3a, 305.9).
    pub fn may_play_the_exiled_card() -> Effect {
        let card = || Objects::Called(Name::IN_TURN);
        Effect::one_by_one(
            Objects::ExiledWithThis,
            Effect::if_else(
                Condition::Matches {
                    what: card(),
                    filter: ObjectFilter::in_zone(FilterZone::Exile)
                        .with(Predicate::TypeFaceUp(vec![CardType::Land])),
                },
                Effect::Optional {
                    effect: Box::new(Effect::PlayLand(card())),
                },
                Effect::may_cast(card(), true),
            ),
        )
    }

    /// "You may copy the exiled card. If you do, you may cast the copy
    /// without paying its mana cost" (each of them, rule 607.3; 707.12):
    /// declining the cast is declining the copy.
    pub fn may_cast_a_copy_of_the_exiled_card() -> Effect {
        Effect::one_by_one(
            Objects::ExiledWithThis,
            Effect::Optional {
                effect: Box::new(Effect::cast_copy_of(Objects::Called(Name::IN_TURN), true)),
            },
        )
    }

    /// "Pay its suspend cost rather than its mana cost" (rules 118.9,
    /// 702.62a), on a `CastIfAble`: cards without one aren't offered.
    /// Anything else is unchanged.
    pub fn for_its_suspend_cost(mut self) -> Effect {
        if let Effect::CastIfAble { cost, .. } = &mut self {
            *cost = Some(OfferedCost::its_suspend_cost());
        }
        self
    }

    /// "You may play [it] [without paying its mana cost]" (rules 701.18b,
    /// 608.2g, 305.3): cast it, or play it as a land if you have a land
    /// play left.
    pub fn may_play_now(what: Objects, free: bool) -> Effect {
        Effect::PlayIfAble {
            what,
            player: PlayerRef::Controller,
            free,
            optional: true,
            mana_from: None,
        }
    }
    /// "[That player] may cast [it]" (rule 608.2c: the player the
    /// instruction names casts it), on a `CastIfAble`; anything else is
    /// unchanged.
    pub fn cast_by(mut self, who: PlayerRef) -> Effect {
        if let Effect::CastIfAble { player, .. } = &mut self {
            *player = who;
        }
        self
    }
    /// "By paying [mana] in addition to its other costs" (rule 118.8), on a
    /// `CastIfAble`; anything else is unchanged.
    pub fn cast_paying_also(mut self, mana: &str) -> Effect {
        if let Effect::CastIfAble { cost, .. } = &mut self {
            *cost = Some(OfferedCost::in_addition(mana));
        }
        self
    }
    /// "Cast that card face down as a 2/2 creature spell. If the creature
    /// that spell becomes would assign or deal damage, be dealt damage or
    /// become tapped, instead it's turned face up and [does so]" (rule
    /// 708.4), on a `CastIfAble`; anything else is unchanged.
    pub fn cast_face_down(mut self) -> Effect {
        if let Effect::CastIfAble { face_down, .. } = &mut self {
            *face_down = true;
        }
        self
    }
    /// "If that spell's mana value is N or less" (rule 601.2b-c), on a
    /// `CastIfAble`; anything else is unchanged.
    pub fn cast_mana_value_at_most(mut self, n: Amount) -> Effect {
        if let Effect::CastIfAble {
            spell_max_mana_value,
            ..
        } = &mut self
        {
            *spell_max_mana_value = Some(n);
        }
        self
    }
    /// "You may play lands and cast spells from among them" (rule 305.1),
    /// on a `CastAnyNumber`; anything else is unchanged.
    pub fn playing_lands(mut self) -> Effect {
        if let Effect::CastAnyNumber { play_lands, .. } = &mut self {
            *play_lands = true;
        }
        self
    }
    /// "Copy [these cards]. You may cast up to `max` of the copies without
    /// paying their mana costs" (rules 707.12, 118.9).
    pub fn cast_copies_free(what: Objects, max: u32) -> Effect {
        Effect::CastCopiesUpTo {
            what,
            max,
            paying_costs: false,
        }
    }
    /// "Copy [these cards]. You may cast any number of the copies" (rule
    /// 707.12: cast paying their costs, 601.2f-h).
    pub fn cast_copies_paying(what: Objects) -> Effect {
        Effect::CastCopiesUpTo {
            what,
            max: u32::MAX,
            paying_costs: true,
        }
    }
    /// A delayed triggered ability (rule 603.7) with no targets of its own.
    /// "[From] deals N damage to [one] and M damage to [another]": the
    /// damage of every part dealt at the same time (rules 120.3, 608.2h;
    /// `Effect::DealDamageAtOnce`).
    pub fn damage_at_once(from: Objects, parts: Vec<(DamageTo, Amount)>) -> Effect {
        Effect::DealDamageAtOnce {
            from,
            parts,
            also: vec![],
        }
    }
    /// "... and [from] deals [amount] damage to [to]": another source's
    /// damage in the same instruction as this `DealDamage` /
    /// `DealDamageAtOnce`, all dealt at the same time (rules 120.3, 120.4a,
    /// 608.2h): "it deals damage equal to its power to target creature and
    /// that creature deals damage equal to its power to this creature",
    /// which isn't a fight (701.14). Any other effect is unchanged.
    pub fn and_deals(self, from: Objects, to: DamageTo, amount: Amount) -> Effect {
        match self {
            Effect::DealDamage {
                from: first,
                to: first_to,
                amount: first_amount,
            } => Effect::DealDamageAtOnce {
                from: first,
                parts: vec![(first_to, first_amount)],
                also: vec![(from, to, amount)],
            },
            Effect::DealDamageAtOnce {
                from: first,
                parts,
                mut also,
            } => {
                also.push((from, to, amount));
                Effect::DealDamageAtOnce {
                    from: first,
                    parts,
                    also,
                }
            }
            other => other,
        }
    }

    /// "[This delayed triggered ability] unless [payer] pays [cost] before
    /// that [step]" (rules 116.2c, 603.7): the delayed trigger, then the
    /// special action that stops it (`MayPayToStopDelayedTrigger`).
    pub fn unless_paid_before(self, payer: PlayerRef, cost: crate::mana::ManaCost) -> Effect {
        Effect::Sequence(vec![
            self,
            Effect::MayPayToStopDelayedTrigger { payer, cost },
        ])
    }
    pub fn delayed(at: crate::state::DelayedAt, effect: Effect) -> Effect {
        Effect::Delayed {
            at,
            effect: Box::new(effect),
            targets: vec![],
            this_turn: false,
        }
    }
    /// A delayed triggered ability with its own targets (rule 603.3d:
    /// chosen as it's put on the stack), which come first in its effect's
    /// target indices, before the objects it was created about.
    pub fn delayed_targeting(
        at: crate::state::DelayedAt,
        targets: Vec<crate::target::TargetSpec>,
        effect: Effect,
    ) -> Effect {
        Effect::Delayed {
            at,
            effect: Box::new(effect),
            targets,
            this_turn: false,
        }
    }
    /// "[When ...] this turn" (rule 603.7b): this delayed triggered ability
    /// ends with the turn if it hasn't triggered.
    pub fn this_turn(self) -> Effect {
        match self {
            Effect::Delayed {
                at,
                effect,
                targets,
                ..
            } => Effect::Delayed {
                at,
                effect,
                targets,
                this_turn: true,
            },
            other => panic!("only delayed triggered abilities last this turn: {other:?}"),
        }
    }
    /// "Until end of turn, you may [...]" (rule 113.1b): the controller
    /// gets these abilities (`Effect::GrantPlayerAbilities`).
    pub fn grant_player_abilities(abilities: Vec<crate::ability::Ability>) -> Effect {
        Effect::GrantPlayerAbilities {
            player: PlayerRef::Controller,
            abilities,
            about: None,
        }
    }
    /// "[That player] ... this turn" (rule 113.1b): each player `player`
    /// denotes gets these abilities until end of turn, "you" in them being
    /// that player.
    pub fn grant_player_abilities_to(
        player: PlayerRef,
        abilities: Vec<crate::ability::Ability>,
    ) -> Effect {
        Effect::GrantPlayerAbilities {
            player,
            abilities,
            about: None,
        }
    }
    /// "[Player] [has / gets] [ability] until end of turn" (rules 113.1b,
    /// 613.10): a static ability given to each player this denotes; wrapped
    /// in `ForAsLongAs` it lasts that long ("that player can't get counters
    /// for as long as this creature remains on the battlefield").
    pub fn player_gets(player: PlayerRef, ability: crate::ability::StaticAbility) -> Effect {
        Effect::GrantPlayerAbilities {
            player,
            abilities: vec![crate::ability::Ability::Static(ability)],
            about: None,
        }
    }
    /// "You control target player during [that player's next turn]" (rule
    /// 724.1): the player target at `target` is controlled for as long as
    /// `during` says.
    pub fn control_player(target: usize, during: ForAsLongAs) -> Effect {
        Effect::ForAsLongAs {
            condition: during,
            effect: Box::new(Effect::player_gets(
                PlayerRef::Controller,
                crate::ability::StaticAbility::controls_player(
                    crate::target::ControllerFilter::TargetPlayer(target),
                ),
            )),
        }
    }
    /// What an effect says of particular objects without changing their
    /// characteristics ("target creature can't block this turn", "if it
    /// would die this turn, exile it instead"): `rule`'s filter is those
    /// objects. It's no ability of theirs, so losing all abilities doesn't
    /// end it (rule 113.12); the controller has it, for the turn or as long
    /// as the effect it's wrapped in says. Rule 611.2c: a set described
    /// (`Objects::Matching`) isn't fixed, since it changes no
    /// characteristics: "creatures you control can't be blocked this turn"
    /// covers those that arrive later. "Those creatures" is a set some
    /// instruction names (`.named(..)`).
    pub fn rule_about(
        what: Objects,
        rule: impl FnOnce(ObjectFilter) -> crate::ability::StaticAbility,
    ) -> Effect {
        match what {
            Objects::Matching(filter) => Effect::this_turn_only(rule(filter)),
            what => Effect::GrantPlayerAbilities {
                player: PlayerRef::Controller,
                abilities: vec![crate::ability::Ability::Static(rule(ObjectFilter::them()))],
                about: Some(what),
            },
        }
    }
    /// "[These creatures] block [that attacker] this turn if able" (rule
    /// 509.1c).
    pub fn must_block(what: Objects, attacker: Objects) -> Effect {
        Effect::restrict(
            what,
            crate::ability::Restriction::BlocksEachIfAble(
                ObjectFilter::in_zone(FilterZone::Any).among(attacker),
            ),
        )
    }
    /// "[These objects] [can't block / must be blocked if able / ...] this
    /// turn" (`Effect::rule_about`).
    pub fn restrict(what: Objects, restriction: crate::ability::Restriction) -> Effect {
        Effect::rule_about(what, |filter| crate::ability::StaticAbility::Restriction {
            filter,
            restriction,
        })
    }
    /// "If [it] would die this turn, exile it instead" (rule 614.1a).
    pub fn exile_instead_of_dying(what: Objects) -> Effect {
        Effect::rule_about(what, |mut it| {
            // Rule 700.4: put into a graveyard from the battlefield.
            it.zone = FilterZone::Battlefield;
            crate::ability::StaticAbility::Replace {
                event: crate::ability::ProposedEvent::PutIntoGraveyard { what: it },
                instead: crate::ability::Instead::Exile,
            }
        })
    }
    /// "If [that spell] would be put into a graveyard, exile it instead"
    /// (rule 614.1a), from wherever it would go there (countered, resolved).
    pub fn exile_instead_of_graveyard(what: Objects) -> Effect {
        Effect::for_the_rest_of_the_game(Effect::rule_about(what, |it| {
            crate::ability::StaticAbility::Replace {
                event: crate::ability::ProposedEvent::PutIntoGraveyard { what: it },
                instead: crate::ability::Instead::Exile,
            }
        }))
    }
    /// "If [it] would leave the battlefield, exile it instead of putting it
    /// anywhere else" (rule 614.1a), for as long as it stays there (400.7).
    pub fn exile_instead_of_leaving(what: Objects) -> Effect {
        Effect::for_the_rest_of_the_game(Effect::rule_about(what, |it| {
            crate::ability::StaticAbility::Replace {
                event: crate::ability::ProposedEvent::LeavesBattlefield { what: it },
                instead: crate::ability::Instead::Exile,
            }
        }))
    }
    /// "The damage [this source] deals can't be prevented this turn" (rule
    /// 615.12).
    pub fn damage_by_cant_be_prevented(what: Objects) -> Effect {
        Effect::rule_about(
            what,
            crate::ability::StaticAbility::damage_from_cant_be_prevented,
        )
    }
    /// "You have no maximum hand size for the rest of the game" (rule
    /// 402.2).
    pub fn no_maximum_hand_size_for_the_rest_of_the_game() -> Effect {
        Effect::for_the_rest_of_the_game(Effect::player_gets(
            PlayerRef::Controller,
            crate::ability::StaticAbility::NoMaximumHandSize,
        ))
    }
    /// "After this phase, there is an additional combat phase" (rule 500.8).
    pub fn additional_combat_phase() -> Effect {
        Effect::AdditionalCombatPhase { only: None }
    }
    /// "After this main phase, there is an additional combat phase followed
    /// by an additional main phase" (rule 500.8).
    pub fn additional_combat_and_main_phase() -> Effect {
        Effect::AdditionalCombatAndMainPhase {
            after_main_phase: None,
        }
    }
    /// `effect` with no end (rule 611.2a), until what it's about is gone.
    pub fn for_the_rest_of_the_game(effect: Effect) -> Effect {
        Effect::ForAsLongAs {
            condition: ForAsLongAs::TheRestOfTheGame,
            effect: Box::new(effect),
        }
    }
    /// "[This] this turn", for something about the game or the controller
    /// ("damage can't be prevented this turn", rule 613.11): the controller
    /// has that static ability until end of turn.
    pub fn this_turn_only(ability: crate::ability::StaticAbility) -> Effect {
        Effect::player_gets(PlayerRef::Controller, ability)
    }
    /// "Scry N" (rule 701.22a); "scry X, where X is ..." with an `Amount`
    /// computed as it resolves (608.2h).
    pub fn scry(n: impl Into<Amount>) -> Effect {
        Effect::Scry(n.into())
    }
    /// "Fateseal N" (rule 701.29a): the top N of an opponent's library.
    pub fn fateseal(n: impl Into<Amount>) -> Effect {
        Effect::Fateseal {
            amount: n.into(),
            library: PlayerRef::EachOpponent,
        }
    }
    /// "Remove any number of [kind] counters from among [these objects]"
    /// (rules 122.1, 608.2d), of any kinds with `None`; its number
    /// (`Amount::named`) is how many.
    pub fn remove_counters_from_among(
        from: Objects,
        counter: impl Into<Option<CounterKind>>,
    ) -> Effect {
        Effect::RemoveCountersFromAmong {
            from,
            counter: counter.into(),
            count: None,
            max: None,
        }
    }
    /// "Remove N [kind] counters from among [these objects]" (rules 122.1,
    /// 608.2d), of any kinds with `None`: that many in all; its number
    /// (`Amount::named`) is how many were removed, fewer than N only if there
    /// were fewer.
    pub fn remove_n_counters_from_among(
        n: impl Into<Amount>,
        counter: impl Into<Option<CounterKind>>,
        from: Objects,
    ) -> Effect {
        Effect::RemoveCountersFromAmong {
            from,
            counter: counter.into(),
            count: Some(n.into()),
            max: None,
        }
    }
    /// "Remove up to N [kind] counters from among [these objects]" (rules
    /// 122.1, 608.2d); its number (`Amount::named`) is how many.
    pub fn remove_up_to_counters_from_among(
        from: Objects,
        counter: CounterKind,
        max: impl Into<Amount>,
    ) -> Effect {
        Effect::RemoveCountersFromAmong {
            from,
            counter: Some(counter),
            count: None,
            max: Some(max.into()),
        }
    }
    /// "Surveil N" (rule 701.25a).
    pub fn surveil(n: i32) -> Effect {
        Effect::Surveil(Amount::Fixed(n))
    }
    /// "Search [A] and/or [B] ..." (rules 608.2d, 701.23a): the player
    /// chooses which of these to search, one or several (a `ChoiceOf` among
    /// every nonempty combination, each `make` of the parts searched
    /// together, `CardSource::Several`).
    pub fn search_and_or(parts: Vec<CardSource>, make: impl Fn(CardSource) -> Effect) -> Effect {
        let n = parts.len();
        let mut options = vec![];
        for mask in 1u32..(1 << n) {
            let chosen: Vec<CardSource> = (0..n)
                .filter(|i| mask & (1 << i) != 0)
                .map(|i| parts[i].clone())
                .collect();
            // Always `Several`, so only a library searched is shuffled.
            options.push(make(CardSource::Several(chosen)));
        }
        // Fewest zones first: each single zone, then the combinations.
        options.sort_by_key(|e| match e {
            Effect::ChooseCards {
                from: CardSource::Several(p),
                ..
            } => p.len(),
            _ => 0,
        });
        Effect::ChoiceOf(options)
    }
    /// "Search your library and/or outside the game for exactly `count`
    /// [filter] cards you own [with different names], then reveal those
    /// cards. [Chooser] chooses `to_hand` of them. Put the chosen cards into
    /// your hand and shuffle the rest into your library" (rules 701.23a,
    /// 400.11b).
    pub fn search_library_and_outside_game(
        filter: ObjectFilter,
        count: u32,
        different_names: bool,
        chooser: PlayerRef,
        to_hand: u32,
    ) -> Effect {
        Effect::SearchLibraryAndOutsideGame {
            filter,
            count,
            different_names,
            chooser,
            to_hand,
            library: true,
            graveyard: false,
        }
    }
    /// "Search your library, graveyard, and/or outside the game for a
    /// [filter] card you own, reveal it, and put it into your hand. If you
    /// search your library this way, shuffle" (rules 701.23a, 400.11b,
    /// 608.2d): the player chooses whether to search the library (the
    /// graveyard and outside the game are searched either way: searching
    /// them or not changes nothing but which cards may be found).
    pub fn search_library_graveyard_and_or_outside_game(filter: ObjectFilter) -> Effect {
        let search = |library| Effect::SearchLibraryAndOutsideGame {
            filter: filter.clone(),
            count: 1,
            different_names: false,
            chooser: PlayerRef::Controller,
            to_hand: 1,
            library,
            graveyard: true,
        };
        Effect::ChoiceOf(vec![search(true), search(false)])
    }
    /// "Search your library for [up to `max`] [filter] card(s), put [them]
    /// [destination], then shuffle" (rules 701.23a, 701.24a); `u32::MAX`
    /// is "any number of".
    pub fn search_library(filter: ObjectFilter, max: u32, destination: CardDestination) -> Effect {
        Effect::Search {
            shuffle: true,
            filter,
            max: Amount::Fixed(i32::try_from(max).unwrap_or(i32::MAX)),
            together: vec![],
            destination,
        }
    }
    /// "Search your library for [a card matching A] and [a card matching
    /// B] ..., put them [destination], then shuffle" (rule 701.23h: one
    /// search for all of them): up to one card for each filter, each
    /// chosen card matching a different one.
    pub fn search_library_for_each(
        filters: Vec<ObjectFilter>,
        destination: CardDestination,
    ) -> Effect {
        let any = ObjectFilter::in_zone(crate::target::FilterZone::Any).any_of(filters.clone());
        Effect::Search {
            shuffle: true,
            filter: any,
            max: Amount::Fixed(filters.len() as i32),
            together: vec![crate::target::Together::EachMatchesADifferent(filters)],
            destination,
        }
    }
    /// "Each player searches their library for [a card], puts it [there],
    /// then shuffles", or finds it another way (`find`: a `Search` or a
    /// `ChooseCards`). Rules 101.4, 608.2e, 701.23i: each of `players` in
    /// APNAP order finds theirs, which are set aside unseen (101.4a), then
    /// they all move at the same time, then each shuffles.
    pub fn each_player_finds(players: PlayerRef, find: Effect) -> Effect {
        Effect::found_together(players, find, |find| find, None)
    }
    /// `each_player_finds` for "each player [who ...] may": `who` says which
    /// of them, and only those who searched shuffle.
    pub fn each_player_may_find(
        players: PlayerRef,
        who: Option<Condition>,
        find: Effect,
    ) -> Effect {
        let searched = Condition::Happened {
            event: EventFilter::new(EventKind::Searched)
                .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
            window: Window::ThisResolution,
        };
        let may = |find| {
            let may = Effect::Optional {
                effect: Box::new(find),
            };
            match who {
                Some(who) => Effect::when(who, may),
                None => may,
            }
        };
        Effect::found_together(players, find, may, Some(searched))
    }
    fn found_together(
        players: PlayerRef,
        mut find: Effect,
        each: impl FnOnce(Effect) -> Effect,
        shuffles_if: Option<Condition>,
    ) -> Effect {
        let (destination, then_shuffle, any_card) = match &mut find {
            Effect::Search {
                filter,
                together,
                destination,
                shuffle,
                ..
            } => (
                std::mem::replace(destination, CardDestination::Stay),
                std::mem::replace(shuffle, false),
                crate::engine::resolve::is_any_card(filter, together),
            ),
            Effect::ChooseCards {
                filter,
                together,
                destination,
                rest,
                ..
            } => {
                let shuffle = *rest == RestDestination::ShuffleLibrary;
                if shuffle {
                    *rest = RestDestination::Stay;
                }
                (
                    std::mem::replace(destination, CardDestination::Stay),
                    shuffle,
                    crate::engine::resolve::is_any_card(filter, together),
                )
            }
            other => panic!("not an effect that finds cards: {other:?}"),
        };
        let found = || Objects::named("found");
        let mut steps = vec![Effect::ForEachPlayer {
            players,
            effect: Box::new(each(find).joining("found")),
        }];
        match destination {
            CardDestination::Hand => {
                // Rule 701.20a: cards with a stated quality are revealed.
                if !any_card {
                    steps.push(Effect::Reveal(found()));
                }
                steps.push(Effect::ReturnToHand(found()));
            }
            CardDestination::TopOfLibrary => steps.push(Effect::PutIntoLibrary {
                what: found(),
                position: LibraryPosition::Top,
            }),
            CardDestination::Battlefield | CardDestination::BattlefieldTapped => {
                steps.push(Effect::PutOntoBattlefield {
                    what: found(),
                    owner_controls: true,
                    under: None,
                    attached_to: None,
                    tapped: destination == CardDestination::BattlefieldTapped,
                    counters: vec![],
                });
            }
            other => panic!("cards aren't put there together: {other:?}"),
        }
        if then_shuffle {
            let shuffle = Effect::Shuffle {
                player: PlayerRef::ThatPlayer,
            };
            steps.push(Effect::ForEachPlayer {
                players,
                effect: Box::new(match shuffles_if {
                    Some(searched) => Effect::when(searched, shuffle),
                    None => shuffle,
                }),
            });
        }
        Effect::seq(steps)
    }
    /// This search without its "then shuffle" (rule 701.24a), for a card
    /// that shuffles once after searching several times ("repeat this
    /// process ... If you search your library this way, shuffle"). Only for
    /// an `Effect::Search`.
    pub fn without_shuffle(self) -> Effect {
        match self {
            Effect::Search {
                filter,
                max,
                together,
                destination,
                ..
            } => Effect::Search {
                filter,
                max,
                together,
                destination,
                shuffle: false,
            },
            other => panic!("without_shuffle on a non-search effect: {other:?}"),
        }
    }
    /// "You win the game" (rule 104.2b).
    pub fn win_the_game() -> Effect {
        Effect::WinGame {
            player: PlayerRef::Controller,
        }
    }
    pub fn exile(what: Objects) -> Effect {
        Effect::Exile {
            what,
            until_source_leaves: false,
        }
    }
    /// "[Objects] [have / get] base power and toughness P/T [until end of
    /// turn]" (rule 613.4b).
    pub fn set_base_power_toughness(
        what: Objects,
        power: Amount,
        toughness: Amount,
        until_end_of_turn: bool,
    ) -> Effect {
        Effect::SetBasePowerToughness {
            what,
            power: Some(power),
            toughness: Some(toughness),
            until_end_of_turn,
        }
    }
    /// "[Its] base power becomes P [until end of turn]" (rule 613.4b): the
    /// base toughness is left alone.
    pub fn set_base_power(what: Objects, power: Amount, until_end_of_turn: bool) -> Effect {
        Effect::SetBasePowerToughness {
            what,
            power: Some(power),
            toughness: None,
            until_end_of_turn,
        }
    }
    /// "Counter target spell" (rule 701.6a), the target at `target`.
    /// "[Effect]. You may repeat this process any number of times" (rule
    /// 608.2c): `Effect::MayRepeat`.
    pub fn may_repeat(effect: Effect) -> Effect {
        Effect::MayRepeat {
            effect: Box::new(effect),
            pay: None,
        }
    }

    /// On a `MayRepeat`: "you may pay [cost]. If you do, repeat this
    /// process"; any other effect is unchanged.
    pub fn paying(mut self, cost: ResolutionCost) -> Effect {
        if let Effect::MayRepeat { pay, .. } = &mut self {
            *pay = Some(cost);
        }
        self
    }

    /// "Remove up to N counters from [these objects]" (rule 122.1;
    /// `u32::MAX`: "any number of counters"): `Effect::RemoveUpToCounters`.
    pub fn remove_up_to_counters(from: Objects, max: u32) -> Effect {
        Effect::RemoveUpToCounters {
            from,
            max: Amount::Fixed(i32::try_from(max).unwrap_or(i32::MAX)),
        }
    }

    pub fn counter(target: impl Into<Objects>) -> Effect {
        Effect::Counter {
            target: target.into(),
            exile_instead: None,
        }
    }
}

impl Effect {
    /// "This creature loses this ability and becomes an Aura enchantment
    /// with enchant creature. Attach it to target creature. You may pay
    /// [cost] to end this effect." (rules 613.1d, 205.1a, 116.2c). It stays
    /// the object it was; when the effect ends it's a creature again, which
    /// can't be attached (704.5p).
    pub fn become_aura_until_paid(cost: crate::mana::ManaCost) -> Effect {
        Effect::Sequence(vec![
            Effect::MayPayToEnd {
                effect: Box::new(Effect::Continuous {
                    what: Objects::This,
                    kind: crate::state::ContinuousEffectKind::Characteristics(
                        CharacteristicChanges {
                            set_types: Some(vec![crate::card::CardType::Enchantment]),
                            set_subtypes: Some(vec!["Aura".into()]),
                            lose_this_ability: true,
                            add_abilities: vec![crate::ability::Ability::Enchant(
                                ObjectFilter::creature(),
                            )],
                            ..Default::default()
                        },
                    ),
                    until_end_of_turn: false,
                }),
                cost,
            },
            Effect::Attach {
                what: Objects::This,
                to: Objects::Target(0),
            },
        ])
    }
}
