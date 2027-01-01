//! Abilities put together from their parts, for card definitions.

use super::{
    Ability, ActivatedAbility, Activator, AsksStatic, Causes, Cost, EnterChoiceKind, FunctionsIn,
    Keyword, ProposedEvent, Restriction, SpellMode, StaticAbility, Trigger, TriggeredAbility,
    WhichAbilities, Who,
};
use crate::effect::{Amount, Condition, Effect};
use crate::mana::{ManaCost, ManaType};
use crate::object::CounterKind;
use crate::target::{FilterZone, ObjectFilter, TargetSpec};

impl StaticAbility {
    /// "You may have [filter creatures] assign [their] combat damage as
    /// though [they] weren't blocked" (an exception to rule 510.1c),
    /// chosen for each creature as it assigns damage.
    pub fn as_though_unblocked(filter: ObjectFilter) -> Self {
        StaticAbility::AssignCombatDamageAsThoughUnblocked {
            filter,
            forced: false,
        }
    }
    /// The same with the choice already made: every blocked matching
    /// attacker assigns its combat damage as though it weren't blocked.
    pub fn as_though_unblocked_forced(filter: ObjectFilter) -> Self {
        StaticAbility::AssignCombatDamageAsThoughUnblocked {
            filter,
            forced: true,
        }
    }
    /// "As this enters or is turned face up, ..." (rule 708.11): this
    /// as-enters choice (`AsEntersBecomes`, `EntersAsCopy`) also applies as
    /// the permanent is turned face up.
    pub fn or_as_turned_face_up(self) -> Self {
        StaticAbility::AlsoAsTurnedFaceUp(Box::new(self))
    }
    /// The as-enters ability itself, whether or not it also applies as the
    /// permanent is turned face up (`AlsoAsTurnedFaceUp`).
    pub fn as_enters(&self) -> &StaticAbility {
        match self {
            StaticAbility::AlsoAsTurnedFaceUp(inner) => inner,
            other => other,
        }
    }
    /// "If this card is in your opening hand, you may begin the game with
    /// it on the battlefield" (rule 103.6a).
    pub fn may_begin_game_on_battlefield() -> Self {
        StaticAbility::MayBeginGameOnBattlefield {
            not_starting_player: false,
            counters: vec![],
            exile_from_hand: 0,
        }
    }
    /// "... and you're not the starting player" (rules 103.1, 103.6a), on
    /// `MayBeginGameOnBattlefield`.
    pub fn if_not_starting_player(mut self) -> Self {
        if let StaticAbility::MayBeginGameOnBattlefield {
            not_starting_player,
            ..
        } = &mut self
        {
            *not_starting_player = true;
        }
        self
    }
    /// "... on the battlefield with [N counters] on it" (rule 103.6a), on
    /// `MayBeginGameOnBattlefield`.
    pub fn beginning_with_counters(mut self, counter: CounterKind, count: u32) -> Self {
        if let StaticAbility::MayBeginGameOnBattlefield { counters, .. } = &mut self {
            counters.push((counter, count));
        }
        self
    }
    /// "If you do, exile [N] card(s) from your hand" (rule 103.6a), on
    /// `MayBeginGameOnBattlefield`.
    pub fn then_exile_from_hand(mut self, count: u32) -> Self {
        if let StaticAbility::MayBeginGameOnBattlefield {
            exile_from_hand, ..
        } = &mut self
        {
            *exile_from_hand = count;
        }
        self
    }
    /// "You may reveal this card from your opening hand. If you do, at the
    /// beginning of the first upkeep, [effect]" (rule 103.6b).
    pub fn may_reveal_from_opening_hand(effect: Effect) -> Self {
        Self::may_reveal_from_opening_hand_at(crate::state::DelayedAt::NextUpkeep, effect)
    }
    /// "You may reveal this card from your opening hand. If you do, [when
    /// / at the beginning of ...], [effect]" (rules 103.6b, 603.7): a
    /// delayed triggered ability created as it's revealed.
    pub fn may_reveal_from_opening_hand_at(at: crate::state::DelayedAt, effect: Effect) -> Self {
        StaticAbility::MayRevealFromOpeningHand {
            effect: Box::new(effect),
            at,
        }
    }
    /// "You may look at an additional N cards each time you surveil"
    /// (rule 701.25a).
    pub fn surveil_looks_at_additional(count: u32) -> Self {
        StaticAbility::SurveilLooksAtAdditional { count }
    }
    /// "Activated abilities of [sources] cost [mana] more to activate"
    /// (rules 602.2b / 601.2f), mana abilities included; narrowed with
    /// `.unless_mana_abilities()` / `.mana_abilities_only()`, a life
    /// payment added with `.plus_life(n)`.
    /// "Activated abilities of [sources] can't be activated" (rules 602.5,
    /// 101.2), mana abilities included, for every player.
    pub fn cant_be_activated(sources: ObjectFilter) -> StaticAbility {
        StaticAbility::Restriction {
            filter: sources,
            restriction: Restriction::abilities_cant_be_activated(),
        }
    }
    /// "[Who] can't activate ..." (relative to this ability's controller)
    /// on `cant_be_activated`.
    pub fn only_by(self, who: Who) -> StaticAbility {
        self.cant_activate(|_, activators, _| *activators = who)
    }
    /// "... with {T} in their activation costs" (107.5) on
    /// `cant_be_activated`.
    pub fn only_tap_abilities(self) -> StaticAbility {
        self.cant_activate(|tap_cost_only, _, _| *tap_cost_only = true)
    }
    /// "... unless they're mana abilities" (605.1a) on `cant_be_activated`.
    pub fn except_mana_abilities(self) -> StaticAbility {
        self.cant_activate(|_, _, abilities| *abilities = WhichAbilities::Excluded)
    }
    /// "... loyalty abilities" (606.3) on `cant_be_activated`.
    pub fn only_loyalty_abilities(self) -> StaticAbility {
        self.cant_activate(|_, _, abilities| *abilities = WhichAbilities::Loyalty)
    }
    /// "... abilities that aren't mana abilities or loyalty abilities"
    /// (605.1a, 606.3) on `cant_be_activated`.
    pub fn except_mana_and_loyalty_abilities(self) -> StaticAbility {
        self.cant_activate(|_, _, abilities| *abilities = WhichAbilities::NeitherManaNorLoyalty)
    }
    /// "Power-up abilities" (702.193a) on `cant_be_activated`.
    pub fn only_power_up_abilities(self) -> StaticAbility {
        self.cant_activate(|_, _, abilities| *abilities = WhichAbilities::PowerUp)
    }
    /// "Players can't cycle cards" (702.29a) on `cant_be_activated`: only
    /// cycling abilities, typecycling included (702.29e-f).
    pub fn only_cycling_abilities(self) -> StaticAbility {
        self.cant_activate(|_, _, abilities| *abilities = WhichAbilities::Cycling)
    }
    /// Refines `cant_be_activated`; anything else is returned unchanged.
    pub(super) fn cant_activate(
        mut self,
        refine: impl FnOnce(&mut bool, &mut Who, &mut WhichAbilities),
    ) -> StaticAbility {
        if let StaticAbility::Restriction {
            restriction:
                Restriction::AbilitiesCantBeActivated {
                    tap_cost_only,
                    activators,
                    abilities,
                },
            ..
        } = &mut self
        {
            refine(tap_cost_only, activators, abilities);
        }
        self
    }
    /// "You control [players]" (rule 724; `StaticAbility::Controlled`).
    pub fn controls_player(players: crate::target::ControllerFilter) -> StaticAbility {
        StaticAbility::ForPlayers {
            players,
            ability: Box::new(StaticAbility::Controlled),
        }
    }
    /// "Spells and abilities your opponents control can't cause you to
    /// [discard cards / sacrifice permanents]" (rule 101.2).
    pub fn opponents_cant_cause_you_to(discard: bool, sacrifice: bool) -> StaticAbility {
        StaticAbility::CantCauseYouTo {
            causes: Causes::OpponentsSpellsAndAbilities,
            discard,
            sacrifice,
            exile: false,
            objects: None,
        }
    }
    /// "[Players] can't play lands" (rules 305.1, 101.2).
    pub fn cant_play_lands(players: Who) -> StaticAbility {
        StaticAbility::CantPlayLands {
            players,
            from: None,
            lands: None,
        }
    }
    /// "[Players] can't play [filter] lands" ("lands with the chosen name
    /// can't be played"; rules 305.1, 101.2, 201.4).
    pub fn cant_play_lands_matching(players: Who, lands: ObjectFilter) -> StaticAbility {
        StaticAbility::CantPlayLands {
            players,
            from: None,
            lands: Some(lands),
        }
    }
    /// "[Players] must attack [defenders] or a planeswalker [they] control
    /// with at least one creature each combat if able" (rule 508.1d).
    pub fn must_attack_with_at_least_one(players: Who, defenders: Who) -> StaticAbility {
        StaticAbility::AttackWithAtLeastOneIfAble {
            players,
            defenders,
            planeswalkers: true,
            battles: false,
        }
    }
    /// "[Players] must attack with at least one creature each combat if
    /// able" (rule 508.1d), whatever it attacks: a player, a planeswalker or
    /// a battle (508.1b).
    pub fn must_attack_with_at_least_one_creature(players: Who) -> StaticAbility {
        StaticAbility::AttackWithAtLeastOneIfAble {
            players,
            defenders: Who::Any,
            planeswalkers: true,
            battles: true,
        }
    }
    /// "[Players] can't gain life" (rule 119.7).
    pub fn cant_gain_life(who: Who) -> StaticAbility {
        StaticAbility::Cant(vec![ProposedEvent::life_gained(who)])
    }
    /// "[Player's] life total can't change" (rules 119.7-119.8): no life is
    /// gained, lost or paid.
    pub fn life_total_cant_change(who: Who) -> StaticAbility {
        StaticAbility::Cant(vec![
            ProposedEvent::life_gained(who),
            ProposedEvent::life_lost(who),
        ])
    }
    /// "Damage doesn't cause [player] to lose life" (rule 120.3a).
    pub fn damage_costs_no_life(who: Who) -> StaticAbility {
        StaticAbility::Cant(vec![ProposedEvent::LifeLost {
            who,
            from_damage: true,
        }])
    }
    /// "[Players] can't get [kind] counters" (rules 122.1, 122.1f); `None`:
    /// counters of any kind.
    pub fn cant_get_counters(who: Who, counter: Option<CounterKind>) -> StaticAbility {
        StaticAbility::Cant(vec![ProposedEvent::counters_put_on_players(
            counter,
            Who::Any,
            who,
        )])
    }
    /// "[Filter] can't have [kind] counters put on [it]" (rules 113.6i,
    /// 122.6): the object's own such ability also works as it enters.
    pub fn cant_have_counters(on: ObjectFilter, counter: Option<CounterKind>) -> StaticAbility {
        StaticAbility::Cant(vec![ProposedEvent::counters_put(on, counter, Who::Any)])
    }
    /// "[Kind] counters can't be removed from [filter]" (rules 122.1,
    /// 101.2): a cost that removes them can't be paid, and a permanent that
    /// keeps its stun counters doesn't untap (122.1d).
    pub fn cant_lose_counters(from: ObjectFilter, counter: Option<CounterKind>) -> StaticAbility {
        StaticAbility::Cant(vec![ProposedEvent::CountersRemoved { from, counter }])
    }
    /// "[Players] can't draw cards" (rule 121.2b).
    pub fn cant_draw(who: Who) -> StaticAbility {
        StaticAbility::cant_draw_more_than(who, 0)
    }
    /// "[Players] can't draw more than N cards each turn" (rule 121.2b).
    pub fn cant_draw_more_than(who: Who, n: u32) -> StaticAbility {
        StaticAbility::Cant(vec![ProposedEvent::Draw {
            who,
            condition: None,
            already_drawn: n,
        }])
    }
    /// "[Players] can't lose the game" (rule 101.1: it beats the rules and
    /// effects that would make them lose, 104.3); an opponent's "you win the
    /// game" (104.2b) still ends it.
    pub fn cant_lose(who: Who) -> StaticAbility {
        StaticAbility::Cant(vec![ProposedEvent::LoseGame { who }])
    }
    /// "[Players] can't win the game" (rules 101.1, 104.2b): an effect
    /// stating that they win does nothing.
    pub fn cant_win(who: Who) -> StaticAbility {
        StaticAbility::Cant(vec![ProposedEvent::WinGame { who }])
    }
    /// "You can't lose the game and your opponents can't win the game".
    pub fn cant_lose_nor_opponents_win() -> StaticAbility {
        StaticAbility::Cant(vec![
            ProposedEvent::LoseGame { who: Who::You },
            ProposedEvent::WinGame { who: Who::Opponent },
        ])
    }
    /// "[Filter] can't enter the battlefield" (rule 614.17d): a filter of
    /// permanents ("lands") is about what it would be there, any other
    /// ("creature cards in graveyards") about the card where it is.
    pub fn cant_enter_battlefield(what: ObjectFilter) -> StaticAbility {
        StaticAbility::Cant(vec![ProposedEvent::Enters { what }])
    }
    /// "[Filter] spells can't be countered" (rule 101.2): of a permanent,
    /// or the spell's own (604.5, `ObjectFilter::spell().this()`).
    pub fn cant_be_countered(spells: ObjectFilter) -> StaticAbility {
        StaticAbility::Cant(vec![ProposedEvent::SpellCountered {
            by: Who::Any,
            what: spells,
            by_spell: None,
        }])
    }
    /// "[Filter] spells can't be countered by [`by`] spells" (rule 101.2).
    pub fn cant_be_countered_by(spells: ObjectFilter, by: ObjectFilter) -> StaticAbility {
        StaticAbility::Cant(vec![ProposedEvent::SpellCountered {
            by: Who::Any,
            what: spells,
            by_spell: Some(by),
        }])
    }
    /// "Abilities can't be countered" (rules 101.2, 701.6a).
    pub fn abilities_cant_be_countered() -> StaticAbility {
        StaticAbility::Cant(vec![ProposedEvent::AbilityCountered])
    }
    /// "[Players] can't search libraries" (rules 701.23, 101.2): no library,
    /// whoever's it is and whatever controls the effect; "then shuffle"
    /// still happens, but "you may search" can't be chosen.
    pub fn cant_search_libraries(who: Who) -> StaticAbility {
        StaticAbility::Cant(vec![ProposedEvent::SearchLibrary {
            who,
            own_effect: false,
        }])
    }
    /// "[Players] can't search libraries. Any player may pay [cost] for
    /// that player to ignore this effect until end of turn" (rules 701.23,
    /// 116.2d).
    pub fn cant_search_libraries_unless_paid(
        who: Who,
        cost: crate::mana::ManaCost,
    ) -> StaticAbility {
        StaticAbility::MayIgnore {
            ability: Box::new(StaticAbility::cant_search_libraries(who)),
            who: crate::effect::PlayerRef::EachPlayer,
            costs: vec![Cost::Mana(cost)],
        }
    }
    /// "Spells and abilities [players] control can't cause their controller
    /// to search their library" (rules 701.23, 101.2); they still shuffle
    /// when told to.
    pub fn cant_search_own_libraries(who: Who) -> StaticAbility {
        StaticAbility::Cant(vec![ProposedEvent::SearchLibrary {
            who,
            own_effect: true,
        }])
    }
    /// "Players can't cast spells from [zones matching the filter]" (rule
    /// 101.2).
    pub fn cant_cast_from(filter: ObjectFilter) -> StaticAbility {
        StaticAbility::cant_cast_from_by(Who::Any, filter)
    }
    /// "[Casters] can't cast spells from [zones matching the filter]".
    pub fn cant_cast_from_by(casters: Who, filter: ObjectFilter) -> StaticAbility {
        StaticAbility::CantCastFrom { filter, casters }
    }
    /// "[Players] can't play land cards from [zone]" (rules 305.1, 101.2).
    pub fn cant_play_lands_from(players: Who, zone: crate::target::FilterZone) -> StaticAbility {
        StaticAbility::CantPlayLands {
            players,
            from: Some(zone),
            lands: None,
        }
    }
    pub fn activation_cost_increase(sources: ObjectFilter, mana: &str) -> StaticAbility {
        StaticAbility::ActivationCostIncrease {
            sources,
            mana: ManaCost::parse(mana).expect("bad mana cost"),
            life: 0,
            costs: vec![],
            abilities: WhichAbilities::Included,
            targeting: None,
            activators: None,
            per_symbol: None,
        }
    }

    /// "... for each [color] mana symbol in their activation costs" (rules
    /// 107.4, 602.1a) on an `ActivationCostIncrease`, or "in their mana costs"
    /// on a `SpellCostsAlso`.
    pub fn for_each_symbol(mut self, color: crate::mana::Color) -> StaticAbility {
        if let StaticAbility::ActivationCostIncrease { per_symbol, .. }
        | StaticAbility::SpellCostsAlso { per_symbol, .. } = &mut self
        {
            *per_symbol = Some(color);
        }
        self
    }

    /// "... that target [filter]" (rule 601.2f, judged with the targets
    /// chosen) on an `ActivationCostIncrease` or `ActivationCostReduction`.
    pub fn that_target(mut self, filter: ObjectFilter) -> StaticAbility {
        if let StaticAbility::ActivationCostIncrease { targeting, .. }
        | StaticAbility::ActivationCostReduction { targeting, .. } = &mut self
        {
            *targeting = Some(filter);
        }
        self
    }

    /// "... unless they're mana abilities" (rule 605.1a) on an
    /// `ActivationCostIncrease`.
    pub fn unless_mana_abilities(mut self) -> StaticAbility {
        if let StaticAbility::ActivationCostIncrease { abilities, .. }
        | StaticAbility::ActivationCostReduction { abilities, .. } = &mut self
        {
            *abilities = WhichAbilities::Excluded;
        }
        self
    }

    /// "Loyalty abilities of [sources] cost ..." (rule 606.3) on an
    /// `ActivationCostIncrease` or `ActivationCostReduction`.
    pub fn loyalty_abilities_only(mut self) -> StaticAbility {
        if let StaticAbility::ActivationCostIncrease { abilities, .. }
        | StaticAbility::ActivationCostReduction { abilities, .. } = &mut self
        {
            *abilities = WhichAbilities::Loyalty;
        }
        self
    }

    /// "[Attackers] can't attack [players `defending` describes] unless
    /// their controller pays [cost] for each of them" (rules 508.1d,
    /// 508.1h): a `CostToAttack` attacking players only, with no other
    /// costs and no X; the modifiers below add those.
    pub fn cost_to_attack(
        attackers: ObjectFilter,
        defending: Who,
        cost: ManaCost,
    ) -> StaticAbility {
        StaticAbility::CostToAttack {
            attackers,
            defending,
            cost,
            planeswalkers: false,
            only_planeswalkers: false,
            other: vec![],
            x_is: None,
        }
    }

    /// "... attack planeswalkers you control" on a `CostToAttack`: attacking
    /// you is free (rule 508.1b: what each creature attacks is declared).
    pub fn only_planeswalkers(mut self) -> StaticAbility {
        if let StaticAbility::CostToAttack {
            only_planeswalkers, ..
        } = &mut self
        {
            *only_planeswalkers = true;
        }
        self
    }

    /// "... attack you or planeswalkers you control" on a `CostToAttack`.
    pub fn or_planeswalkers(mut self) -> StaticAbility {
        if let StaticAbility::CostToAttack { planeswalkers, .. } = &mut self {
            *planeswalkers = true;
        }
        self
    }

    /// "[Blockers] can't block unless their controller pays [cost] for each
    /// of them" (rules 509.1c-d): a `CostToBlock` whatever they block, with
    /// no other costs and no X; the modifiers below add those.
    pub fn cost_to_block(blockers: ObjectFilter, cost: ManaCost) -> StaticAbility {
        StaticAbility::CostToBlock {
            blockers,
            cost,
            attackers: None,
            other: vec![],
            x_is: None,
        }
    }

    /// "... can't block [filter creatures] unless ... for each of those
    /// creatures" on a `CostToBlock`.
    pub fn blocking(mut self, filter: ObjectFilter) -> StaticAbility {
        if let StaticAbility::CostToBlock { attackers, .. } = &mut self {
            *attackers = Some(filter);
        }
        self
    }

    /// Costs other than mana ("unless you sacrifice two Islands", rules
    /// 508.1h, 509.1d) on a `CostToAttack` or `CostToBlock`.
    pub fn with_other_costs(mut self, costs: Vec<Cost>) -> StaticAbility {
        if let StaticAbility::CostToAttack { other, .. }
        | StaticAbility::CostToBlock { other, .. } = &mut self
        {
            *other = costs;
        }
        self
    }

    /// "... where X is [amount]" (rule 107.3c) on a `CostToAttack` or
    /// `CostToBlock` whose cost has an X. Given to a player by a resolving
    /// ability ("creatures can't attack this turn unless ... {X}"), the
    /// amount is fixed as it resolves (608.2h; `Amount::X`: the X announced).
    pub fn with_x_is(mut self, amount: Amount) -> StaticAbility {
        if let StaticAbility::CostToAttack { x_is, .. } | StaticAbility::CostToBlock { x_is, .. } =
            &mut self
        {
            *x_is = Some(amount);
        }
        self
    }

    /// "Abilities [who] activate ... cost {N} less / more" (rule 602.2) on
    /// an `ActivationCostReduction` or `ActivationCostIncrease`.
    pub fn activated_by(mut self, who: Who) -> StaticAbility {
        if let StaticAbility::ActivationCostReduction { activators, .. }
        | StaticAbility::ActivationCostIncrease { activators, .. } = &mut self
        {
            *activators = Some(who);
        }
        self
    }

    /// "Mana abilities of [sources] cost ..." (rule 605.1a) on an
    /// `ActivationCostIncrease`.
    pub fn mana_abilities_only(mut self) -> StaticAbility {
        if let StaticAbility::ActivationCostIncrease { abilities, .. } = &mut self {
            *abilities = WhichAbilities::Only;
        }
        self
    }

    /// "... cost an additional [costs] to activate" (rules 118.8, 602.2b)
    /// on an `ActivationCostIncrease`.
    pub fn plus_costs(mut self, more: Vec<Cost>) -> StaticAbility {
        if let StaticAbility::ActivationCostIncrease { costs, .. } = &mut self {
            *costs = more;
        }
        self
    }

    /// "... cost an additional N life to activate" (rules 602.2b, 119.4)
    /// on an `ActivationCostIncrease`.
    pub fn plus_life(mut self, n: u32) -> StaticAbility {
        if let StaticAbility::ActivationCostIncrease { life, .. } = &mut self {
            *life = n;
        }
        self
    }
}

impl Ability {
    /// "This" in a static ability an effect gives a player ("creatures attack
    /// Gideon Jura if able") is the permanent that gave it, not what stands
    /// for the player's abilities in the command zone. An activated or
    /// triggered ability finds it another way (`GameObject::origin`).
    pub(crate) fn name_source(&mut self, source: crate::ids::ObjectId) {
        use crate::target::{Predicate, SourceRelation};
        struct Named(crate::ids::ObjectId);
        impl crate::walk::Visitor for Named {
            // "Remove an echo counter from this enchantment instead".
            fn objects(&mut self, o: &mut crate::effect::Objects) -> bool {
                if matches!(o, crate::effect::Objects::This) {
                    *o = crate::effect::Objects::Matching(
                        crate::target::ObjectFilter::in_zone(crate::target::FilterZone::Any)
                            .with(Predicate::ObjectIn(vec![self.0])),
                    );
                }
                true
            }
            fn predicate(&mut self, p: &mut Predicate) -> bool {
                if matches!(
                    p,
                    Predicate::Source(SourceRelation::Itself)
                        | Predicate::Is(crate::effect::Objects::This)
                ) {
                    *p = Predicate::ObjectIn(vec![self.0]);
                }
                true
            }
            // "This" in an ability it grants in turn is what has that one.
            fn ability(&mut self, _: &mut Ability) -> bool {
                false
            }
        }
        if let Ability::Static(st) = self {
            crate::walk::Walk::walk(st, &mut Named(source));
        }
    }

    /// Rule 113.6b: a static ability that says it works in its owner's
    /// graveyard ("as long as this card is in your graveyard, ..."): it
    /// functions there, and the card's other abilities don't.
    pub(crate) fn works_in_graveyard(&self) -> bool {
        matches!(self, Ability::Static(StaticAbility::Conditional { condition, .. })
            if condition.says_this_in_graveyard())
    }
    /// Whether this is a static ability matching `pred`, or one that gives
    /// such an ability to something.
    pub(crate) fn says_static(&self, pred: AsksStatic) -> bool {
        fn says(st: &StaticAbility, pred: AsksStatic) -> bool {
            pred(st)
                || match st {
                    StaticAbility::Conditional { ability, .. }
                    | StaticAbility::MayIgnore { ability, .. }
                    | StaticAbility::ForPlayers { ability, .. } => says(ability, pred),
                    StaticAbility::GrantAbility { ability, .. } => ability.says_static(pred),
                    StaticAbility::SetCharacteristics { changes, .. } => {
                        changes.add_abilities.iter().any(|a| a.says_static(pred))
                    }
                    _ => false,
                }
        }
        matches!(self, Ability::Static(st) if says(st, pred))
    }
    /// Rule 113.6g: a static ability of a spell that says it works while
    /// that spell is on the stack ("as long as this spell is on the stack,
    /// ..."): it applies to other objects from there.
    pub(crate) fn works_on_the_stack(&self) -> bool {
        matches!(self, Ability::Static(StaticAbility::Conditional { condition, .. })
            if condition.says_this_on_the_stack())
    }
    /// Rule 113.6b: a static ability that says it works in the command zone
    /// ("as long as [this] is in the command zone or on the battlefield,
    /// ..."): it functions there, and the card's other abilities don't.
    pub(crate) fn works_in_command_zone(&self) -> bool {
        matches!(self, Ability::Static(StaticAbility::Conditional { condition, .. })
            if condition.says_this_in_command_zone())
    }
    /// "As long as [this] isn't on the battlefield, it's [changes]" (rule
    /// 113.6b): in every other zone, on the stack and outside the game.
    pub fn while_not_on_the_battlefield(changes: crate::effect::CharacteristicChanges) -> Ability {
        Ability::Static(StaticAbility::Conditional {
            condition: crate::effect::Condition::this_isnt_on_the_battlefield(),
            ability: Box::new(StaticAbility::SetCharacteristics {
                filter: ObjectFilter::in_zone(crate::target::FilterZone::Any).this(),
                changes,
            }),
        })
    }
    /// Rule 113.6b: whether it's an ability `while_not_on_the_battlefield`
    /// writes.
    pub(crate) fn works_off_the_battlefield(&self) -> bool {
        matches!(self, Ability::Static(StaticAbility::Conditional { condition, ability })
            if *condition == crate::effect::Condition::this_isnt_on_the_battlefield()
                && matches!(&**ability, StaticAbility::SetCharacteristics { filter, .. }
                    if *filter == ObjectFilter::in_zone(crate::target::FilterZone::Any).this()))
    }
    /// Rule 605.1a: an activated mana ability (`ActivatedAbility::mana_ability`).
    pub fn is_mana_ability(&self) -> bool {
        matches!(self, Ability::Activated(a) if a.mana_ability)
    }
    /// "You may cast this card from [your graveyard / exile]" (rules 601.3,
    /// 113.6f).
    pub fn may_cast_this_from(zone: crate::target::FilterZone) -> Ability {
        Ability::MayCastThisFrom(zone)
    }

    /// "You may pay [cost] rather than pay this spell's mana cost" (rule
    /// 118.9), with no condition and nothing but mana.
    pub fn alternative_cost(cost: ManaCost) -> Ability {
        Ability::AlternativeCost {
            cost,
            condition: None,
            additional: vec![],
            spend_only_mana_from: None,
        }
    }

    /// "Spend only mana produced by [sources] to cast it this way" on an
    /// alternative cost (rules 118.9, 601.2h); other abilities unchanged.
    pub fn spending_only_mana_from(mut self, sources: ObjectFilter) -> Ability {
        if let Ability::AlternativeCost {
            spend_only_mana_from,
            ..
        } = &mut self
        {
            *spend_only_mana_from = Some(sources);
        }
        self
    }
}

impl Ability {
    /// `{T}: Add {mana}.`
    pub fn tap_for_mana(mana: ManaType) -> Ability {
        Ability::Activated(ActivatedAbility {
            mana_ability: true,
            ..ActivatedAbility::new(vec![Cost::Tap], vec![], Effect::add_mana(mana))
        })
    }

    /// `{T}: Add {A} or {B}.` / `{T}: Add one mana of any color.`
    pub fn tap_for_mana_of_choice(options: &[ManaType]) -> Ability {
        let effect = Effect::produce(crate::effect::ManaProduce::Choice {
            options: options.to_vec(),
            count: 1,
        });
        Ability::Activated(ActivatedAbility {
            mana_ability: true,
            ..ActivatedAbility::new(vec![Cost::Tap], vec![], effect)
        })
    }

    /// The types to choose among when it's exactly "{T}: Add {A} or {B}."
    /// ([`Ability::tap_for_mana_of_choice`]), with nothing else to it.
    pub(crate) fn tap_mana_choice(&self) -> Option<&[ManaType]> {
        let Ability::Activated(a) = self else {
            return None;
        };
        let Some(crate::effect::ManaProduce::Choice { options, count: 1 }) =
            a.effect.mana_produced()
        else {
            return None;
        };
        (*self == Ability::tap_for_mana_of_choice(options)).then_some(options)
    }

    pub fn activated(costs: Vec<Cost>, targets: Vec<TargetSpec>, effect: Effect) -> Ability {
        Ability::Activated(ActivatedAbility::new(costs, targets, effect))
    }

    /// "[Costs]: Add [mana]": a mana ability (rule 605.1a: no target, could
    /// add mana, not a loyalty ability).
    pub fn mana_ability(costs: Vec<Cost>, effect: Effect) -> Ability {
        Ability::Activated(ActivatedAbility {
            mana_ability: true,
            ..ActivatedAbility::new(costs, vec![], effect)
        })
    }

    /// "[Who] may activate this ability" (rule 602.1b) on an activated
    /// ability; any other ability is returned unchanged.
    pub fn activated_by(self, activator: Activator) -> Ability {
        match self {
            Ability::Activated(a) => Ability::Activated(ActivatedAbility { activator, ..a }),
            other => other,
        }
    }

    /// "Activate only as a sorcery" (rule 602.5d) on an activated ability
    /// (a mana ability too, 605.3a); any other ability is returned
    /// unchanged.
    pub fn activate_only_as_sorcery(self) -> Ability {
        match self {
            Ability::Activated(a) => Ability::Activated(ActivatedAbility {
                sorcery_speed: true,
                ..a
            }),
            other => other,
        }
    }

    /// "Activate only as an instant" (rule 602.5e) on an activated ability:
    /// a mana ability that can't be activated while paying a cost
    /// (`ActivatedAbility::only_as_instant`), and so may ask something as it
    /// resolves; any other ability is returned unchanged.
    pub fn activate_only_as_instant(self) -> Ability {
        match self {
            Ability::Activated(a) => Ability::Activated(ActivatedAbility {
                only_as_instant: true,
                ..a
            }),
            other => other,
        }
    }

    /// "Activate only once each turn" (rule 602.5b) on an activated
    /// ability; any other ability is returned unchanged.
    pub fn activate_only_once_each_turn(self) -> Ability {
        match self {
            Ability::Activated(a) => Ability::Activated(ActivatedAbility {
                once_per_turn: true,
                ..a
            }),
            other => other,
        }
    }

    /// "X is [amount]" on an activated ability (rule 107.3c: the text
    /// defines X; its controller doesn't choose it): computed as it's
    /// activated, before its costs are paid. "Remove all [kind] counters
    /// from this: ... the number of counters removed this way" is
    /// `Cost::RemoveXCounters` with X the counters on it (rule 122.1). On
    /// a triggered ability, computed as it triggers
    /// (`TriggeredAbility::x_is`); any other ability is returned unchanged.
    pub fn with_x_is(self, x: Amount) -> Ability {
        match self {
            Ability::Activated(a) => Ability::Activated(ActivatedAbility { x_is: Some(x), ..a }),
            Ability::Triggered(t) => Ability::Triggered(TriggeredAbility { x_is: Some(x), ..t }),
            other => other,
        }
    }

    /// "X can't be 0" / "remove one or more [counters]" on an activated
    /// ability (rules 107.3a, 602.2b: X is announced as it's activated, and
    /// the text forbids a smaller value): activating it with a smaller X is
    /// illegal. Joined with any "activate only if" condition it has; any
    /// other ability is returned unchanged.
    pub fn x_at_least(self, n: u32) -> Ability {
        match self {
            Ability::Activated(mut a) => {
                let minimum = Condition::AmountAtLeast {
                    amount: Amount::X,
                    n: n as i32,
                };
                a.condition = Some(match a.condition.take() {
                    Some(c) => Condition::All(vec![c, minimum]),
                    None => minimum,
                });
                Ability::Activated(a)
            }
            other => other,
        }
    }

    /// A loyalty ability (rules 113.5, 606): `[+N or -N]: [effect]`.
    pub fn loyalty(change: i32, targets: Vec<TargetSpec>, effect: Effect) -> Ability {
        Ability::Activated(ActivatedAbility {
            sorcery_speed: true,
            ..ActivatedAbility::new(vec![Cost::Loyalty(change)], targets, effect)
        })
    }

    /// A "[−X]: [effect]" loyalty ability (rule 107.7): X is chosen as it's
    /// activated and removed from the permanent.
    pub fn loyalty_minus_x(targets: Vec<TargetSpec>, effect: Effect) -> Ability {
        Ability::Activated(ActivatedAbility {
            sorcery_speed: true,
            ..ActivatedAbility::new(vec![Cost::LoyaltyMinusX], targets, effect)
        })
    }

    /// "Enchant creature".
    pub fn enchant(filter: ObjectFilter) -> Ability {
        Ability::Enchant(filter)
    }

    /// "[Filter] have [keyword]".
    pub fn grant(filter: ObjectFilter, keyword: Keyword) -> Ability {
        Ability::Static(StaticAbility::GrantAbility {
            filter,
            ability: Box::new(Ability::Keyword(keyword)),
        })
    }

    pub fn triggered(trigger: Trigger, targets: Vec<TargetSpec>, effect: Effect) -> Ability {
        Ability::Triggered(TriggeredAbility::new(trigger, targets, effect))
    }

    /// A triggered ability with an intervening "if" (rule 603.4).
    pub fn triggered_if(
        trigger: Trigger,
        condition: Condition,
        targets: Vec<TargetSpec>,
        effect: Effect,
    ) -> Ability {
        Ability::Triggered(TriggeredAbility {
            condition: Some(condition),
            ..TriggeredAbility::new(trigger, targets, effect)
        })
    }

    /// A modal triggered ability (rule 700.2; the mode is chosen as it is
    /// put on the stack, 603.3c). `once` = "choose one that hasn't been chosen".
    pub fn triggered_modal(
        trigger: Trigger,
        condition: Option<Condition>,
        modes: Vec<(Vec<TargetSpec>, Effect)>,
        once: bool,
    ) -> Ability {
        Ability::Triggered(TriggeredAbility {
            condition,
            modes: modes
                .into_iter()
                .map(|(targets, effect)| SpellMode::new(targets, effect))
                .collect(),
            modes_once: once,
            ..TriggeredAbility::new(trigger, vec![], Effect::Sequence(vec![]))
        })
    }

    /// A modal triggered ability that chooses `n` different modes ("Choose
    /// two —", rule 700.2d), each resolving in the order chosen.
    pub fn triggered_modal_choose(
        trigger: Trigger,
        condition: Option<Condition>,
        n: u32,
        modes: Vec<(Vec<TargetSpec>, Effect)>,
    ) -> Ability {
        match Self::triggered_modal(trigger, condition, modes, false) {
            Ability::Triggered(mut t) => {
                t.choose = n;
                Ability::Triggered(t)
            }
            _ => unreachable!(),
        }
    }

    /// "Choose one that hasn't been chosen —" (rule 700.2) for a modal
    /// triggered or activated ability.
    pub fn modes_once(self) -> Ability {
        match self {
            Ability::Triggered(mut t) => {
                t.modes_once = true;
                Ability::Triggered(t)
            }
            Ability::Activated(mut a) => {
                a.modes_once = true;
                Ability::Activated(a)
            }
            other => other,
        }
    }

    /// "Choose one at random —" for a modal triggered ability (rules
    /// 700.2, 700.2b): nobody chooses its mode.
    pub fn modes_at_random(self) -> Ability {
        match self {
            Ability::Triggered(mut t) => {
                t.modes_at_random = true;
                Ability::Triggered(t)
            }
            other => other,
        }
    }

    /// "Choose one that hasn't been chosen this turn —" (rule 700.2).
    pub fn modes_once_each_turn(self) -> Ability {
        match self {
            Ability::Triggered(mut t) => {
                t.modes_once_each_turn = true;
                Ability::Triggered(t)
            }
            Ability::Activated(mut a) => {
                a.modes_once_each_turn = true;
                Ability::Activated(a)
            }
            other => other,
        }
    }

    /// "Choose [up to] X —" for a modal triggered ability (rule 700.2d), X
    /// computed as it's put on the stack; with `choosing_up_to`, fewer.
    pub fn choosing_amount(self, x: Amount) -> Ability {
        match self {
            Ability::Triggered(mut t) => {
                t.choose_amount = Some(x);
                Ability::Triggered(t)
            }
            other => other,
        }
    }

    /// "Choose one or both" / "choose one or more —" for a modal
    /// triggered ability (rule 700.2d): between `min` and its `choose`
    /// modes.
    pub fn choosing_at_least(self, min: u32) -> Ability {
        match self {
            Ability::Triggered(mut t) => {
                t.choose_up_to = true;
                t.choose_min = Some(min);
                Ability::Triggered(t)
            }
            other => other,
        }
    }

    /// "You may choose [N] —" for a modal triggered ability (rule 700.2):
    /// no mode, or exactly its `choose` modes (written as "up to N, at
    /// least N", which no other text means: `choose_up_to` with
    /// `choose_min` equal to `choose`).
    pub fn choosing_all_or_none(self) -> Ability {
        match self {
            Ability::Triggered(mut t) => {
                t.choose_up_to = true;
                t.choose_min = Some(t.choose.max(1));
                Ability::Triggered(t)
            }
            other => other,
        }
    }

    /// "Choose up to [one / N] —" for a modal triggered ability (rule
    /// 700.2b): no mode (or fewer than N) may be chosen.
    pub fn choosing_up_to(self) -> Ability {
        match self {
            Ability::Triggered(mut t) => {
                t.choose_up_to = true;
                Ability::Triggered(t)
            }
            other => other,
        }
    }

    /// "This ability triggers only once." (rule 603.2: for the object's
    /// lifetime; a new object, 400.7, may trigger it again). Leaves anything
    /// but a triggered ability unchanged.
    pub fn triggers_only_once(self) -> Ability {
        match self {
            Ability::Triggered(mut t) => {
                t.once_ever = true;
                Ability::Triggered(t)
            }
            other => other,
        }
    }

    /// "This ability triggers only once each turn." on a triggered ability
    /// built otherwise (with an intervening "if", say). Leaves anything but
    /// a triggered ability unchanged.
    pub fn triggers_only_once_each_turn(self) -> Ability {
        match self {
            Ability::Triggered(mut t) => {
                t.once_per_turn = true;
                Ability::Triggered(t)
            }
            other => other,
        }
    }

    /// "This ability triggers only [twice] each turn" (rule 603.2h).
    pub fn triggers_only_times_each_turn(self, times: u32) -> Ability {
        match self {
            Ability::Triggered(mut t) => {
                t.times_per_turn = Some(times);
                Ability::Triggered(t)
            }
            other => other,
        }
    }

    /// "This ability triggers only once each turn."
    pub fn triggered_once_per_turn(
        trigger: Trigger,
        targets: Vec<TargetSpec>,
        effect: Effect,
    ) -> Ability {
        Ability::Triggered(TriggeredAbility {
            once_per_turn: true,
            ..TriggeredAbility::new(trigger, targets, effect)
        })
    }

    /// A triggered ability that works while the card is in a graveyard (113.6).
    pub fn triggered_from_graveyard(
        trigger: Trigger,
        condition: Option<Condition>,
        targets: Vec<TargetSpec>,
        effect: Effect,
    ) -> Ability {
        Ability::Triggered(TriggeredAbility {
            condition,
            functions_in: FunctionsIn::Graveyard,
            ..TriggeredAbility::new(trigger, targets, effect)
        })
    }

    /// A triggered ability that works while the card is face up in exile
    /// (rule 113.6b: "if this card is exiled with an egg counter on it").
    pub fn triggered_in_exile(
        trigger: Trigger,
        condition: Option<Condition>,
        targets: Vec<TargetSpec>,
        effect: Effect,
    ) -> Ability {
        Ability::Triggered(TriggeredAbility {
            condition,
            functions_in: FunctionsIn::Exile,
            ..TriggeredAbility::new(trigger, targets, effect)
        })
    }

    /// "Eminence — [trigger], if [this] is in the command zone or on the
    /// battlefield, [effect]" (rules 113.6b, 603.4, 207.2c): it functions in
    /// both, and checks again as it resolves. The static form is
    /// `Ability::as_long_as(Condition::this_in_command_zone_or_on_battlefield(), ..)`.
    pub fn eminence(trigger: Trigger, targets: Vec<TargetSpec>, effect: Effect) -> Ability {
        Ability::Triggered(TriggeredAbility {
            condition: Some(Condition::this_in_command_zone_or_on_battlefield()),
            functions_in: FunctionsIn::CommandOrBattlefield,
            ..TriggeredAbility::new(trigger, targets, effect)
        })
    }

    /// A triggered ability that works only while the card is in the command
    /// zone ("if [this] is in the command zone", rule 113.6b).
    pub fn triggered_in_command_zone(
        trigger: Trigger,
        targets: Vec<TargetSpec>,
        effect: Effect,
    ) -> Ability {
        Ability::Triggered(TriggeredAbility {
            condition: Some(Condition::this_in_command_zone()),
            functions_in: FunctionsIn::Command,
            ..TriggeredAbility::new(trigger, targets, effect)
        })
    }

    /// "At the beginning of your first upkeep, if [this] is in your command
    /// zone, [effect]" (rules 113.6b, 503.1).
    pub fn at_your_first_upkeep_in_command_zone(effect: Effect) -> Ability {
        Ability::Triggered(TriggeredAbility {
            condition: Some(Condition::All(vec![
                Condition::your_first_upkeep(),
                Condition::this_in_command_zone(),
            ])),
            functions_in: FunctionsIn::Command,
            ..TriggeredAbility::new(Trigger::your_upkeep(), vec![], effect)
        })
    }

    pub fn when_enters(effect: Effect) -> Ability {
        Self::triggered(Trigger::this_enters(), vec![], effect)
    }

    /// The ability as written, without the granter a static ability
    /// recorded on it as it granted it (rule 201.5a,
    /// `ActivatedAbility::granted_by` / `TriggeredAbility::granted_by`): for
    /// comparing a granted ability with a printed one.
    pub fn without_granter(&self) -> Ability {
        match self {
            Ability::Activated(a) => Ability::Activated(ActivatedAbility {
                granted_by: None,
                ..a.clone()
            }),
            Ability::Triggered(t) => Ability::Triggered(TriggeredAbility {
                granted_by: None,
                ..t.clone()
            }),
            Ability::BeamMeUp {
                cost, cant_return, ..
            } => Ability::BeamMeUp {
                cost: cost.clone(),
                cant_return: cant_return.clone(),
                granted_by: None,
            },
            other => other.clone(),
        }
    }

    pub fn when_dies(effect: Effect) -> Ability {
        Self::triggered(Trigger::this_dies(), vec![], effect)
    }

    /// "Do this only once each turn" (rule 603.2h) on a triggered ability.
    pub fn do_only_once_each_turn(self) -> Ability {
        match self {
            Ability::Triggered(mut t) => {
                t.do_only_once_each_turn = true;
                Ability::Triggered(t)
            }
            other => panic!("only triggered abilities: {other:?}"),
        }
    }

    /// The ability's oracle text, shown when it's on the stack. Every
    /// triggered and activated (non-mana) ability of a card carries one;
    /// keyword builders (`prowess`, `ward`, `crew`) set their own.
    pub fn with_text(self, text: &str) -> Ability {
        match self {
            Ability::Triggered(mut t) => {
                t.text = Some(text.to_string());
                Ability::Triggered(t)
            }
            Ability::Activated(mut a) => {
                a.text = Some(text.to_string());
                Ability::Activated(a)
            }
            other => panic!("only triggered and activated abilities have text: {other:?}"),
        }
    }

    /// "This ability can't be copied" on an activated ability (rule
    /// 113.6g).
    pub fn cant_be_copied(self) -> Ability {
        match self {
            Ability::Activated(mut a) => {
                a.cant_be_copied = true;
                Ability::Activated(a)
            }
            other => panic!("only an activated ability is marked so: {other:?}"),
        }
    }

    /// "[Player] chooses target ..." on a triggered ability (rules 603.3d /
    /// 601.2c): its targets are chosen by the player `chooser` denotes as
    /// it triggers (`TriggeredAbility::targets_chosen_by`).
    pub fn targets_chosen_by(self, chooser: crate::effect::PlayerRef) -> Ability {
        match self {
            Ability::Triggered(mut t) => {
                t.targets_chosen_by = Some(chooser);
                Ability::Triggered(t)
            }
            other => panic!("only a triggered ability's targets are chosen so: {other:?}"),
        }
    }

    /// "This spell has flash as long as [condition]": a static ability
    /// granting the spell flash, which functions only on the stack (rule
    /// 113.6e), where the spell has flash while the condition holds (layer
    /// 6, so "a spell that has flash" sees it); rule 601.3d: its controller
    /// may begin to cast it as though it had flash if the condition is met.
    /// (Unlike "you may cast this spell as though it had flash if ...",
    /// `Ability::FlashIf`, which never gives the spell flash.)
    pub fn has_flash_as_long_as(condition: Condition) -> Ability {
        Self::as_long_as(
            condition,
            StaticAbility::GrantAbility {
                filter: ObjectFilter::in_zone(FilterZone::Stack).this(),
                ability: Box::new(Ability::Keyword(Keyword::Flash)),
            },
        )
    }

    /// Rule 601.3d: the condition of "this spell has flash as long as
    /// [condition]" (`Ability::has_flash_as_long_as`), under which the
    /// spell may begin to be cast as though it had flash.
    pub fn flash_on_the_stack_if(&self) -> Option<&Condition> {
        let Ability::Static(StaticAbility::Conditional { condition, ability }) = self else {
            return None;
        };
        match &**ability {
            StaticAbility::GrantAbility { filter, ability }
                if filter.zone == FilterZone::Stack
                    && filter.is_only_itself()
                    && **ability == Ability::Keyword(Keyword::Flash) =>
            {
                Some(condition)
            }
            _ => None,
        }
    }

    /// "Spend only mana produced by [sources] to cast this spell" (rules
    /// 106.6, 601.2h).
    pub fn spend_only_mana_from(sources: ObjectFilter) -> Ability {
        Ability::SpendOnlyManaFrom(sources)
    }

    /// "You can't spend mana to cast this spell" (rule 601.2h): no source's
    /// mana may pay for it. What pays for mana in its cost without being
    /// mana still does (convoke 702.51a, delve 702.66a).
    pub fn cant_spend_mana_to_cast() -> Ability {
        Ability::SpendOnlyManaFrom(ObjectFilter::nothing())
    }

    /// "As long as [condition], [static ability]".
    pub fn as_long_as(condition: Condition, ability: StaticAbility) -> Ability {
        Ability::Static(StaticAbility::Conditional {
            condition,
            ability: Box::new(ability),
        })
    }

    pub fn when_attacks(effect: Effect) -> Ability {
        Self::triggered(Trigger::this_attacks(), vec![], effect)
    }

    /// An activated ability restricted to once each turn (rule 602.5b).
    pub fn activated_once_per_turn(
        costs: Vec<Cost>,
        targets: Vec<TargetSpec>,
        effect: Effect,
    ) -> Ability {
        Ability::Activated(ActivatedAbility {
            once_per_turn: true,
            ..ActivatedAbility::new(costs, targets, effect)
        })
    }

    /// "[This] is also a [type], [type], and [type]" (rules 604.3, 613.3):
    /// a characteristic-defining ability adding creature types.
    pub fn is_also_creature_types(subtypes: &[&str]) -> Ability {
        Ability::Static(StaticAbility::CharacteristicSubtypes(
            subtypes.iter().map(|s| s.to_string()).collect(),
        ))
    }

    pub fn enters_tapped() -> Ability {
        Ability::Static(StaticAbility::EntersTapped {
            filter: ObjectFilter::attached_self(),
        })
    }

    /// "[Cost]: [Effect]. Activate only as a sorcery." (rule 602.5d).
    pub fn activated_sorcery(
        costs: Vec<Cost>,
        targets: Vec<TargetSpec>,
        effect: Effect,
    ) -> Ability {
        Ability::Activated(ActivatedAbility {
            sorcery_speed: true,
            ..ActivatedAbility::new(costs, targets, effect)
        })
    }

    /// "As this enters, sacrifice any number of [filter]" (rule 614.13),
    /// entering with `counters_each` +1/+1 counters for each.
    pub fn as_enters_sacrifice(filter: ObjectFilter, counters_each: u32) -> Ability {
        Ability::Static(StaticAbility::AsEntersSacrifice {
            filter,
            counters_each,
            becomes_their_total: false,
        })
    }

    /// "As this enters, exile any number of [filter]" (rule 614.13).
    pub fn as_enters_exile(filter: ObjectFilter) -> Ability {
        Ability::Static(StaticAbility::AsEntersExile {
            filter,
            max: None,
            min: None,
            then: None,
        })
    }

    /// "As this enters, exile [n] [filter]" (rules 614.13, 609.3: as many
    /// as there are, when fewer).
    pub fn as_enters_exile_exactly(filter: ObjectFilter, n: Amount) -> Ability {
        Ability::Static(StaticAbility::AsEntersExile {
            filter,
            max: Some(n.clone()),
            min: Some(n),
            then: None,
        })
    }

    /// "As this enters, exile up to [max] [filter]. It enters with [then,
    /// over the cards exiled this way]" (rules 614.13, 107.3m, 614.1c).
    pub fn as_enters_exile_up_to(filter: ObjectFilter, max: Amount, then: Effect) -> Ability {
        Ability::Static(StaticAbility::AsEntersExile {
            filter,
            max: Some(max),
            min: None,
            then: Some(Box::new(then)),
        })
    }

    /// "As this enters, choose a [filter]" (rule 614.12a), with `then` done
    /// to the chosen object as it enters (614.1c), if any.
    pub fn as_enters_choose_object(filter: ObjectFilter, then: Option<Effect>) -> Ability {
        Ability::Static(StaticAbility::AsEntersChooseObject {
            filter,
            then: then.map(Box::new),
            optional: false,
            count: 1,
            any_number: false,
        })
    }

    /// "As this enters, you may [do something to] a [filter]. If you do,
    /// [then]" (rules 614.12a, 614.1c): `then` follows only if an object
    /// was chosen, with it as `Name::CHOSEN`.
    pub fn as_enters_may_choose_object(filter: ObjectFilter, then: Effect) -> Ability {
        Ability::Static(StaticAbility::AsEntersChooseObject {
            filter,
            then: Some(Box::new(then)),
            optional: true,
            count: 1,
            any_number: false,
        })
    }

    /// "As this enters, you may [put] N [filter objects] [somewhere]. If you
    /// do, [then]" (rules 614.12a, 614.1c): exactly `count` different
    /// objects, or none; `then` follows only if they were chosen, with them
    /// as `Name::CHOSEN`.
    pub fn as_enters_may_choose_objects(filter: ObjectFilter, count: u32, then: Effect) -> Ability {
        Ability::Static(StaticAbility::AsEntersChooseObject {
            filter,
            then: Some(Box::new(then)),
            optional: true,
            count,
            any_number: false,
        })
    }

    /// "As this enters, you may reveal any number of [filter cards]. [Then,
    /// with the cards revealed this way]" (rules 614.12a, 614.1c, 107.1c):
    /// any number of different objects, none included; `then` follows with
    /// them as `Name::CHOSEN` (none when none was chosen).
    pub fn as_enters_may_choose_any_number(filter: ObjectFilter, then: Effect) -> Ability {
        Ability::Static(StaticAbility::AsEntersChooseObject {
            filter,
            then: Some(Box::new(then)),
            optional: true,
            count: 1,
            any_number: true,
        })
    }

    /// "As this becomes attached to [an object matching `to`], choose a
    /// [kind]" (rules 701.3a, 607.2d).
    pub fn as_becomes_attached_choose(to: ObjectFilter, kind: EnterChoiceKind) -> Ability {
        Ability::Static(StaticAbility::AsBecomesAttachedChoose { to, kind })
    }

    /// "As this enters, choose a [kind]".
    pub fn as_enters_choose(kind: EnterChoiceKind) -> Ability {
        Ability::Static(StaticAbility::AsEntersChoose {
            kind,
            look_at_opponents_hand: false,
            among: vec![],
            among_opponents_hands: false,
            by_opponent: false,
            abilities: vec![],
        })
    }

    /// "As this enters, an opponent chooses a [kind]" (rule 614.12a).
    pub fn as_enters_opponent_chooses(kind: EnterChoiceKind) -> Ability {
        Ability::Static(StaticAbility::AsEntersChoose {
            kind,
            look_at_opponents_hand: false,
            among: vec![],
            among_opponents_hands: false,
            by_opponent: true,
            abilities: vec![],
        })
    }

    /// "As this enters, each opponent reveals their hand. You choose the
    /// name of a [kind] card revealed this way" (rules 701.20a, 614.12a).
    pub fn as_enters_choose_among_opponents_hands(kind: EnterChoiceKind) -> Ability {
        Ability::Static(StaticAbility::AsEntersChoose {
            kind,
            look_at_opponents_hand: false,
            among: vec![],
            among_opponents_hands: true,
            by_opponent: false,
            abilities: vec![],
        })
    }

    /// "As this enters, choose [A, B, or C]" (rule 614.12a): a choice of
    /// `kind` limited to the answers listed ("choose Elemental, Elf, ...,
    /// or Treefolk"; "a card type other than creature" lists the others).
    pub fn as_enters_choose_among(kind: EnterChoiceKind, among: &[&str]) -> Ability {
        Ability::Static(StaticAbility::AsEntersChoose {
            kind,
            look_at_opponents_hand: false,
            among: among.iter().map(|a| a.to_string()).collect(),
            among_opponents_hands: false,
            by_opponent: false,
            abilities: vec![],
        })
    }

    /// "As this enters, choose [`count`] abilities from among [`among`]"
    /// (rules 607.2d, 614.12a) and the linked "[objects `filter` matches]
    /// have each of the chosen abilities": both abilities.
    pub fn as_enters_choose_abilities(
        count: usize,
        among: &[Keyword],
        filter: ObjectFilter,
    ) -> Vec<Ability> {
        let mut options: Vec<Vec<Keyword>> = vec![vec![]];
        for _ in 0..count {
            // Each choice so far with one listed after its last.
            options = options
                .iter()
                .flat_map(|chosen| {
                    let after = chosen
                        .last()
                        .and_then(|last| among.iter().position(|k| k == last))
                        .map_or(0, |i| i + 1);
                    among[after..]
                        .iter()
                        .map(|k| [chosen.as_slice(), std::slice::from_ref(k)].concat())
                })
                .collect();
        }
        let granted = among.iter().map(|k| {
            let with_it = options
                .iter()
                .enumerate()
                .filter(|(_, o)| o.contains(k))
                .map(|(i, _)| Condition::AnchorWordChosen(i))
                .collect();
            Ability::as_long_as(
                Condition::Any(with_it),
                StaticAbility::GrantAbility {
                    filter: filter.clone(),
                    ability: Box::new(Ability::Keyword(*k)),
                },
            )
        });
        let granted: Vec<Ability> = granted.collect();
        let mut all = vec![Ability::Static(StaticAbility::AsEntersChoose {
            kind: EnterChoiceKind::AnchorWord,
            look_at_opponents_hand: false,
            among: vec![],
            among_opponents_hands: false,
            by_opponent: false,
            abilities: options,
        })];
        all.extend(granted);
        all
    }

    /// "As this enters, it becomes your choice of ..." (rule 208.2b).
    pub fn as_enters_becomes(options: Vec<crate::effect::CharacteristicChanges>) -> Ability {
        Ability::Static(StaticAbility::AsEntersBecomes {
            options,
            by_coin_flip: false,
        })
    }

    /// "As this enters, flip a coin. If the coin comes up heads, it enters
    /// as [heads]. If it comes up tails, it enters as [tails]" (rules
    /// 705.1-705.2, 614.1c).
    pub fn as_enters_flip_coin_becomes(
        heads: crate::effect::CharacteristicChanges,
        tails: crate::effect::CharacteristicChanges,
    ) -> Ability {
        Ability::Static(StaticAbility::AsEntersBecomes {
            options: vec![heads, tails],
            by_coin_flip: true,
        })
    }

    /// "[Filter] get +P/+T".
    pub fn anthem(filter: ObjectFilter, power: i32, toughness: i32) -> Ability {
        Ability::Static(StaticAbility::ModifyPowerToughness {
            filter,
            power: Amount::Fixed(power),
            toughness: Amount::Fixed(toughness),
        })
    }
}
