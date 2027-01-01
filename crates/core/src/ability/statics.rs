//! Static abilities (rule 604).

use super::{
    Ability, ActivatedKeyword, Causes, CommanderText, CopyExceptions, Cost, EnterChoiceKind,
    EntryAction, Instead, Keyword, KeywordAbility, PreventionAmount, ProposedEvent, Restriction,
    TapCost, WhichAbilities, Who, cause_or_entering, is_one, is_yes, is_zero_u32, next_upkeep, one,
    yes,
};
use crate::effect::{Amount, Condition, Effect};
use crate::event::EventFilter;
use crate::mana::ManaCost;
use crate::object::CounterKind;
use crate::target::ObjectFilter;
use serde::{Deserialize, Serialize};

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
#[walk(node = static_ability)]
pub enum StaticAbility {
    /// "[Filter permanents] enter tapped" (a replacement effect, 614.1c).
    EntersTapped { filter: ObjectFilter },
    /// "[Filter permanents] enter untapped" (a replacement effect, 614.1c),
    /// whatever the instruction putting them there says; with "enters
    /// tapped" effects, the order of rule 616.1 decides.
    EntersUntapped { filter: ObjectFilter },
    /// "[This creature] enters prepared" (rules 723.3a, 614.1c: a
    /// replacement effect modifying how it enters; the copy of its prepare
    /// spell is created as it gains the designation, 723.3c).
    EntersPrepared { filter: ObjectFilter },
    /// "[Filter creatures] enter tapped and attacking" (rules 614.1c,
    /// 508.4): a replacement effect modifying how they enter; what each
    /// attacks is its controller's choice as it enters (an "as this
    /// enters" choice, `EnterChoiceKind::AttackTarget`, when there's more
    /// than one), unless another effect putting it onto the battlefield
    /// attacking specifies it (508.4e). It's attacking only under the rules
    /// of 506.3 (a creature, its controller the attacking player).
    EntersTappedAndAttacking { filter: ObjectFilter },
    /// "As this enters, you may behold a [quality]. If you don't, it enters
    /// tapped" (rules 614.12, 701.4a): answered as an "as this enters"
    /// choice (`EnterChoiceKind::BeholdOrEnterTapped`). A filter naming the
    /// hand is "you may reveal a [quality] card from your hand" (701.20a;
    /// `StaticAbility::reveal_from_hand_or_enters_tapped`).
    BeholdOrEntersTapped { filter: ObjectFilter },
    /// "You may have this enter tapped. If you do, [effect]" (rules 614.1c,
    /// 614.12a): answered as an "as this enters" choice
    /// (`EnterChoiceKind::MayEnterTapped`). `then` is followed as it enters
    /// for its controller with it as "this", as `AsEntersEffect` is.
    MayEnterTapped { then: Box<Effect> },
    /// "[Filter permanents] enter with N [kind] counters [if condition]"
    /// (rules 614.1c, 122.6a: put there by its controller), N computed for
    /// the source's controller. Granted by a resolving effect ("that
    /// creature enters with ... for each ..."), N is fixed as the effect
    /// is created (608.2h).
    EntersWithCounters {
        filter: ObjectFilter,
        counter: CounterKind,
        count: Amount,
        condition: Option<Condition>,
    },
    /// "[Filter permanents] enter with [two +1/+1 counters and a lifelink
    /// counter] [if condition]" (rules 614.1c, 122.6a): one replacement
    /// effect for counters of several kinds, so that an effect that changes
    /// how many counters are put on it sees them all (614.5, 614.16).
    EntersWithCountersOfKinds {
        filter: ObjectFilter,
        counters: Vec<(CounterKind, u32)>,
        condition: Option<Condition>,
    },
    /// "For each kind of counter on [this], [filter permanents] enter with a
    /// counter of that kind on them" (rules 614.1c, 122.6a).
    EntersWithEachKindOfCounter { filter: ObjectFilter },
    /// "[Filter permanents] enter as [a Mutant in addition to their other
    /// types]" (rules 614.1c, 611.2e): a replacement effect modifying how
    /// they enter; the changes apply from the moment each enters (so its
    /// "enters" triggers and 614.12 see them) for as long as it stays on
    /// the battlefield.
    EntersAs {
        filter: ObjectFilter,
        changes: crate::effect::CharacteristicChanges,
    },
    /// "[Filter] get +X/+Y" (layer 7c, rule 613.4c), X and Y computed for
    /// the source's controller with the source as "this".
    ModifyPowerToughness {
        filter: ObjectFilter,
        power: Amount,
        toughness: Amount,
    },
    /// "[Filter] have [ability]" (layer 6, 613.1f): keywords are
    /// `Ability::Keyword`.
    GrantAbility {
        filter: ObjectFilter,
        ability: Box<Ability>,
    },
    /// Characteristic-defining power/toughness (604.3, 613.4a): "*/*",
    /// printed on the card it defines (604.3a).
    CharacteristicPowerToughness { power: Amount, toughness: Amount },
    /// Characteristic-defining subtypes (604.3, 613.3): "[this] is also a
    /// Cleric, Rogue, Warrior, and Wizard", printed on the card it defines,
    /// adding these subtypes in every zone before other layer-4 effects.
    CharacteristicSubtypes(Vec<String>),
    /// "[Filter] is/are a ..." (rule 613): type, color, ability and base
    /// power/toughness changes to whatever matches ("enchanted permanent",
    /// "this creature", "nonbasic lands", "all Swamps").
    SetCharacteristics {
        filter: ObjectFilter,
        changes: crate::effect::CharacteristicChanges,
    },
    /// "As long as [condition], [ability]" (rule 611.3a: static effects
    /// apply only while their condition holds).
    Conditional {
        condition: Condition,
        ability: Box<StaticAbility>,
    },
    /// A combat or untap restriction on [filter] (rules 508.1d, 509.1b,
    /// 502.2): "can't attack", "can't be blocked by ...", "attacks each
    /// combat if able", "doesn't untap".
    Restriction {
        filter: ObjectFilter,
        restriction: Restriction,
    },
    /// A replacement effect (rule 614.1a): "if [event] would happen,
    /// [instead]".
    Replace {
        event: ProposedEvent,
        instead: Instead,
    },
    /// A prevention effect (rule 615.1): "prevent all [combat] damage that
    /// would be dealt [to filter permanents] [to players] [by filter
    /// sources]"; with neither `to` nor `to_player`, damage to anything.
    /// Rule 609.7c: `from` matches a source wherever it is, permanent or
    /// not; `ObjectFilter::affected` in it is the permanent that would be
    /// dealt the damage ("dealt to a creature by another creature if they
    /// share a color").
    Prevent {
        combat: Option<bool>,
        to: Option<ObjectFilter>,
        /// "... to you" / "... to a player": damage to a player `Who`
        /// describes (relative to this ability's controller).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        to_player: Option<Who>,
        from: Option<ObjectFilter>,
        /// How much of each damage event it prevents (rule 615.10).
        #[serde(default, skip_serializing_if = "PreventionAmount::is_all")]
        amount: PreventionAmount,
        /// "... and [effect]" (rule 615.5: an additional effect, right after
        /// the prevention), followed for this ability's controller with its
        /// source as "this"; `Amount::EventAmount` is the damage prevented
        /// ("put that many +1/+1 counters on him"). Rule 615.12: it happens
        /// even when the damage can't be prevented, with the damage the effect
        /// applied to. Rule 510.2: without `from` ("if damage would be dealt
        /// to [it]") the effect applies once to all the damage dealt to it at
        /// the same time, and follows this once, after that damage; with
        /// `from` ("if a source [you control] would deal damage",
        /// `ObjectFilter::in_zone(FilterZone::Any)` for any source) it applies
        /// to each source's damage, and `then` names that source
        /// `Objects::Triggering` ("the source's controller draws cards equal
        /// to the damage prevented this way":
        /// `ControllerOf(That::Triggering)`, `Amount::PreventedThisWay`), and
        /// what it would have been dealt to `Objects::TriggeringOther`.
        /// Without `from`, what the damage would have been dealt to is
        /// `Objects::Triggering` ("put a +1/+1 counter on that creature for
        /// each 1 damage prevented this way").
        #[serde(default, skip_serializing_if = "Option::is_none")]
        then: Option<Box<Effect>>,
    },
    /// "[Filter creatures] can't attack [you] unless their controller pays
    /// [cost] for each [of them] that's attacking [you]" (rules 508.1d,
    /// 508.1h): a cost to attack, per matching attacker attacking a player
    /// `defending` describes (relative to this ability's controller).
    /// Written with `StaticAbility::cost_to_attack(..)` and its modifiers.
    CostToAttack {
        attackers: ObjectFilter,
        defending: Who,
        cost: ManaCost,
        /// "... attack you or planeswalkers you control". With `defending`
        /// anyone ("can't attack unless ..."), whatever is attacked, a
        /// battle too.
        #[serde(default)]
        planeswalkers: bool,
        /// "... can't attack planeswalkers you control unless ...": only an
        /// attack on a planeswalker costs this, not one on the player.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        only_planeswalkers: bool,
        /// Costs other than mana (rule 508.1h: "can't attack unless you
        /// sacrifice two Islands"), paid with the declaration's payment
        /// (`AdditionalCost::Sacrifice`, ...), judged with the attacker as
        /// "this".
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        other: Vec<Cost>,
        /// "Pays {X} for each of those creatures, where X is [amount]"
        /// (rules 508.1d, 508.1h, 107.3c: the text defines X): each X in
        /// `cost` is this amount, computed for this ability's controller as
        /// the attackers are declared. `None`: the cost has no X.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        x_is: Option<Amount>,
    },
    /// "No more than N creatures can attack [you] each combat" (rule
    /// 508.1c: a restriction on the declaration of attackers as a whole):
    /// at most N of the declared attackers attack a player `defending`
    /// describes, relative to this ability's controller (planeswalkers and
    /// battles aren't counted), or at most N attack at all with `None`.
    MaxAttackersEachCombat {
        n: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        defending: Option<Who>,
    },
    /// "No more than N creatures can block each combat" (rule 509.1b: a
    /// restriction on the declaration of blockers as a whole), however many
    /// attackers each of them blocks.
    MaxBlockersEachCombat { n: u32 },
    /// "[Players] must attack [defenders] or a planeswalker they control
    /// with at least one creature each combat if able" (rule 508.1d): one
    /// requirement on the declaration of attackers as a whole, obeyed when
    /// at least one creature attacks such a player (or, with
    /// `planeswalkers`, a planeswalker such a player controls; with
    /// `battles`, a battle such a player protects, 508.1b). `players` and
    /// `defenders` are relative to this ability's controller. "[Players]
    /// must attack with at least one creature each combat if able" is
    /// obeyed by attacking anything. Written with
    /// `StaticAbility::must_attack_with_at_least_one(..)` and
    /// `StaticAbility::must_attack_with_at_least_one_creature(..)`.
    AttackWithAtLeastOneIfAble {
        players: Who,
        defenders: Who,
        #[serde(default)]
        planeswalkers: bool,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        battles: bool,
    },
    /// "[Filter creatures] can't block [filter creatures] unless their
    /// controller pays [cost] for each of those creatures" (rules
    /// 509.1c-d): a cost to block, for each matching blocker, or with
    /// `attackers`, for each matching attacker a matching blocker blocks
    /// ("can't block creatures with power 3 or greater unless you pay
    /// {1}"). Written with `StaticAbility::cost_to_block(..)` and its
    /// modifiers.
    CostToBlock {
        blockers: ObjectFilter,
        cost: ManaCost,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        attackers: Option<ObjectFilter>,
        /// Costs other than mana, as in `CostToAttack` (rule 509.1d).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        other: Vec<Cost>,
        /// What each X in `cost` is, as in `CostToAttack` (107.3c).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        x_is: Option<Amount>,
    },
    /// "[Players / your opponents] can't cast [filter] spells" (rule 101.2:
    /// the prohibition wins). Rule 601.3a: the spell is judged with the
    /// choices made while proposing it (the value of X counts toward its
    /// mana value on the stack, 202.3e).
    CantCast { spells: ObjectFilter, casters: Who },
    /// "[You / players] can't play lands" (rules 305.1, 101.2: the
    /// prohibition wins over any permission to play one).
    ///
    /// With `from`, only lands played from that zone ("your opponents
    /// can't play land cards from graveyards"). With `lands`, only lands
    /// that match it ("lands with the chosen name can't be played", 201.4).
    /// Written with `StaticAbility::cant_play_lands` /
    /// `cant_play_lands_from` / `cant_play_lands_matching`.
    CantPlayLands {
        players: Who,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        from: Option<crate::target::FilterZone>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        lands: Option<ObjectFilter>,
    },
    /// "[You] can cast spells only any time [you] could cast a sorcery"
    /// (rules 307.1, 101.2: the restriction wins over flash): a player's
    /// ability, given to opponents with `ForPlayers` ("each opponent can
    /// cast spells only any time they could cast a sorcery"). Casting a
    /// spell while another resolves (608.2g) isn't affected.
    CastOnlyAsSorcery,
    /// "[Spells and abilities your opponents control / triggered abilities
    /// you control] can't cause you to [discard cards / sacrifice or exile
    /// permanents]" (rule 101.2): an effect of one makes this ability's
    /// controller do none of it, and gives them no option to. Paying the
    /// cost of a spell or ability isn't caused by an effect. (Its older
    /// name, in saved states, is for opponents' spells and abilities.)
    #[serde(alias = "OpponentsCantCauseYouTo")]
    CantCauseYouTo {
        #[serde(default)]
        causes: Causes,
        discard: bool,
        sacrifice: bool,
        /// Exile a permanent they control.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        exile: bool,
        /// Only these permanents ("creature tokens you control"), judged
        /// for this ability's controller; `None`: any.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        objects: Option<ObjectFilter>,
    },
    /// "For each {B} in a cost, you may pay 2 life rather than pay that
    /// mana": of every cost its controller pays, a spell's, an ability's, a
    /// special action's or one paid as something resolves (rules 118.1,
    /// 601.2h, 602.2b, 118.12, 118.13; `Payment::phyrexian_life`,
    /// `GameState::life_for_mana`). It changes how a cost is paid, not the
    /// cost.
    PayLifeForMana(crate::mana::Color),
    /// A player's ability: they ignore the effect of `source`'s static
    /// abilities that offered it (rule 116.2d: "any player may pay [cost]
    /// for that player to ignore this effect until end of turn"); given by
    /// taking that special action, until end of turn. `source` is that
    /// permanent as it was then (a new object after a zone change, 400.7,
    /// isn't ignored).
    IgnoresEffectOf { source: crate::ids::ObjectId },
    /// A player's ability "you can't play cards from your hand" (rule
    /// 101.2: the prohibition wins): no spell is cast from their hand
    /// (601.2a, 601.3) and no land played from it (305.1); cards elsewhere
    /// stay playable. Given by `Effect::player_gets` ("until your
    /// next turn, ... they can't play cards from their hand").
    CantPlayFromHand,
    /// "Planeswalkers' loyalty abilities you activate cost an additional
    /// [+N / −N] to activate" (rule 606.5: combined with the ability's own
    /// loyalty cost into one).
    AdditionalLoyaltyCost(i32),
    /// "You may spend [color] mana as though it were mana of any color to
    /// pay the activation costs of [filter]'s abilities" (rule 609.4b);
    /// `mana` `None`: any mana, colorless included ("you may spend mana as
    /// though it were mana of any color to activate those abilities"). (A
    /// state saved when `mana` was always a color reads as that color.)
    SpendAsThoughAnyColor {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        mana: Option<crate::mana::Color>,
        abilities_of: ObjectFilter,
        /// "Mana of any type": as though it were colorless too.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        any_type: bool,
    },
    /// "You may spend mana [other than `except` mana] only as though it were
    /// colorless mana" (rule 609.4b), for every cost its controller pays: it
    /// pays a generic or colorless cost, never a colored one, whatever else
    /// lets them spend it (101.2).
    SpendManaOnlyAsColorless {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        except: Option<crate::mana::Color>,
    },
    /// "You may spend [mana / white mana] as though it were mana of any
    /// color / red mana" (rule 609.4b), for every cost its controller pays,
    /// or only "to cast [`spells`] spells": `mana` is the mana spent
    /// (`None`: any mana, colorless included), `as_color` what it counts as
    /// (`None`: any color). It changes only how the cost may be paid, not
    /// the cost or what mana was spent. Builder
    /// `StaticAbility::spend_mana_as_though`, `.for_spells(..)`.
    SpendManaAsThough {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        mana: Option<crate::mana::Color>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        as_color: Option<crate::mana::Color>,
        /// Only to cast spells matching this (judged as the spell is cast,
        /// 601.2f-h); `None`: every cost.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        spells: Option<ObjectFilter>,
        /// "Mana from snow sources" (rules 609.4b, 106.3): only mana a snow
        /// source produced is spent this way.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        snow_only: bool,
    },
    /// "Spells [casters] cast that target this [permanent] cost an
    /// additional N life to cast" (rules 601.2f, 118.8: an additional cost
    /// added to the total cost; 119.4: it can be paid only with that much
    /// life), `casters` relative to this ability's controller; once for
    /// each such ability of each permanent the spell targets.
    TargetingThisCostsLife { casters: Who, life: u32 },
    /// "Spells [casters] cast that target this [permanent] cost {N} more to
    /// cast" (rule 601.2f: a cost increase, determined after the targets
    /// are chosen in 601.2c), `casters` relative to this ability's
    /// controller; once for each such ability of each permanent the spell
    /// targets.
    TargetingThisCostsMore { casters: Who, amount: u32 },
    /// "Spells [casters] cast that target [target] cost {N} less to cast"
    /// (rules 601.2f, 118.7a: a reduction of generic mana, determined
    /// after the targets are chosen in 601.2c), `casters` relative to this
    /// ability's controller and `target` judged with this ability's source
    /// as "this" ("this creature": `ObjectFilter::attached_self()`;
    /// "enchanted player": `ControllerFilter::EnchantedPlayer`); once for
    /// each such ability, however many of the spell's targets match.
    TargetingCostsLess {
        casters: Who,
        target: crate::target::TargetFilter,
        amount: u32,
    },
    /// "[Filter] spells you cast have [ability]" (rule 610.5: each spell
    /// gains it as it's cast, so e.g. affinity reduces its cost).
    SpellsYouCastHave {
        spells: ObjectFilter,
        ability: Box<Ability>,
    },
    /// "This spell can't be copied" (rule 113.6g: it functions on the
    /// stack): an effect that would copy it creates no copy.
    CantBeCopied,
    /// "As you cascade, [effect]" (rule 702.85b): an action its controller
    /// may take with the cards their cascade ability exiled, after the
    /// exiling and before choosing whether to cast the last one (or, with
    /// none to cast, before the rest go to the bottom). The effect is part
    /// of the cascade ability's resolution: `Name::EXILED` is the
    /// exiled cards, "you" the cascading player.
    AsYouCascade(Box<crate::effect::Effect>),
    /// "You may play an additional land on each of your turns" (rule 305.2a).
    AdditionalLand,
    /// "[Each player / each opponent] may play an additional land on each
    /// of their turns" (rules 305.2, 305.2a), `who` relative to this
    /// ability's controller.
    PlayersPlayAdditionalLand { who: Who },
    /// "You may play any number of lands on each of your turns" (rule
    /// 305.2: no limit on the number).
    AnyNumberOfLands,
    /// "Plotting [cards] costs {amount} less" (rules 702.170e, 118.7a): the
    /// generic mana of the plot special action's cost, when this ability's
    /// controller plots a card matching `cards` (judged where it is before
    /// it's exiled: "cards from your hand" is a hand filter).
    PlotCostReduction { cards: ObjectFilter, amount: u32 },
    /// "You may plot [cards]" (rule 702.170f): the plot abilities of the
    /// cards matching `cards` function where they are (the top of your
    /// library), and plotting one exiles it from there.
    MayPlot { cards: ObjectFilter },
    /// "[Spells matching the filter] you cast cost {amount} less" (rule 118.7a),
    /// optionally once per object matching `per`, counted as the total cost
    /// is determined (601.2f) for this ability's controller with its source
    /// as "this" ("for each card exiled with [this]").
    CostReduction {
        spells: ObjectFilter,
        amount: u32,
        per: Option<ObjectFilter>,
    },
    /// "[Spells matching the filter] you cast cost {X} less to cast, where X
    /// is [amount]" (rule 118.7a: a reduction of the generic mana), X
    /// computed as the total cost is determined (601.2f) for this ability's
    /// controller with its source as "this".
    CostReductionBy {
        spells: ObjectFilter,
        amount: Amount,
    },
    /// "[Spells matching the filter] you cast cost [mana symbols] less to
    /// cast" (rules 118.7b-d: each colored or colorless symbol reduces that
    /// mana, or generic mana when the cost has none of it left), once per
    /// object matching `per` if given ("for each land you control with a
    /// flood counter on it"; none, no reduction).
    CostReductionMana {
        spells: ObjectFilter,
        mana: ManaCost,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        per: Option<ObjectFilter>,
        /// "This effect reduces only the amount of colored mana you pay":
        /// a colored symbol the cost has no mana of that color left for
        /// reduces nothing (the exception the card states to 118.7c's
        /// generic fallback). Built with `.reducing_only_colored_mana()`.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        colored_only: bool,
    },
    /// "Activated abilities of [filter sources] cost {N} less to activate"
    /// (rules 602.2b / 601.2f / 118.7a: a reduction of the generic mana in
    /// the activation cost, never below {0}), N computed for this
    /// ability's controller with its source as "this". Mana abilities
    /// included. With `targeting`, only abilities activated with a target
    /// matching it ("... that target this creature"), judged once the
    /// targets are chosen (601.2c before 601.2f), the same way. With
    /// `min_mana`, "this effect can't reduce the mana in that cost to less
    /// than [one] mana": it stops where the cost's mana (its mana value, X
    /// as chosen) would drop below that (601.2f: such reductions are
    /// applied before the others, the order best for the player). Written
    /// with `StaticAbility::activation_cost_reduction` /
    /// `activation_cost_reduction_targeting`, then `.leaving_at_least(n)`,
    /// narrowed by kind (`abilities`, `.unless_mana_abilities()`) and by
    /// who activates them (`activators`, `.activated_by(..)`).
    ActivationCostReduction {
        sources: ObjectFilter,
        amount: Amount,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        targeting: Option<ObjectFilter>,
        #[serde(default, skip_serializing_if = "is_zero_u32")]
        min_mana: u32,
        /// Which of those abilities it reduces, by kind (605.1a, 606.3):
        /// "abilities ... that aren't mana abilities".
        #[serde(default, skip_serializing_if = "WhichAbilities::is_included")]
        abilities: WhichAbilities,
        /// Whose activations it reduces ("abilities you activate", 602.2:
        /// relative to this ability's controller); `None` for anyone's.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        activators: Option<Who>,
    },
    /// "Your maximum hand size is N" (rule 402.2: an effect may set it),
    /// N computed for this ability's controller with its source as "this"
    /// whenever the hand size is asked ("seven minus the number of those
    /// card types"; 613.10: effects on players); never below 0. A saved
    /// number reads as `Amount::Fixed`.
    MaximumHandSize(#[serde(deserialize_with = "crate::effect::amount_or_number")] Amount),
    /// "Your maximum hand size is increased by N" / "reduced by N"
    /// (negative; rule 402.2): a change to whatever maximum hand size the
    /// player has, applied with the other hand-size effects in timestamp
    /// order (613.11), N computed for this ability's controller with its
    /// source as "this". A player with no maximum hand size keeps none;
    /// the size never goes below 0. Give it to opponents with
    /// `ForPlayers`.
    MaximumHandSizeChange(Amount),
    /// A static ability that affects players ("you ...": "your maximum hand
    /// size is N", "you play with your hand revealed") given to `players`
    /// rather than the controller ("your opponents play with their hands
    /// revealed", "the chosen player's maximum hand size is four"; rule
    /// 613.10: effects on players), `players` judged relative to this
    /// object's controller and with it as the source.
    ForPlayers {
        players: crate::target::ControllerFilter,
        ability: Box<StaticAbility>,
    },
    /// "[Spells matching the filter] cost {amount} more to cast" (rules
    /// 601.2f, 118.7): a cost increase, for any caster. The filter is
    /// matched against the spell being cast with this ability's controller
    /// as "you" ("spells your opponents cast").
    CostIncrease { spells: ObjectFilter, amount: u32 },
    /// "[Spells matching the filter] cost {X} more to cast, where X is
    /// [amount]" (rules 601.2f, 118.7): a generic cost increase, for any
    /// caster, X computed as the total cost is determined for this
    /// ability's controller with its source as "this" and the spell's
    /// chosen targets as the targets ("spells your opponents cast cost {1}
    /// more to cast for each target": `Amount::TargetsChosen`). The
    /// counterpart of `CostReductionBy`.
    CostIncreaseBy {
        spells: ObjectFilter,
        amount: Amount,
    },
    /// "[Spells matching the filter] cost [mana symbols] more to cast"
    /// ("black spells you cast cost {B} more to cast", rule 601.2f: a cost
    /// increase added to the total cost, colored symbols included), for
    /// any caster; the filter is matched as for `CostIncrease`.
    CostIncreaseMana {
        spells: ObjectFilter,
        mana: ManaCost,
    },
    /// "Activated abilities of [filter sources] cost [mana] more to
    /// activate" (rules 602.2b / 601.2f: a cost increase added to the
    /// activation cost before reductions apply); the filter is judged for
    /// this ability's controller with its source as "this" ("enchanted
    /// creature"). `abilities` says which of them it applies to: all,
    /// "unless they're mana abilities", or "mana abilities of this land"
    /// (605.1a); `life` is an additional life payment it adds ("cost an
    /// additional 1 life to activate", 119.4). Built with
    /// `StaticAbility::activation_cost_increase(..)`, narrowed by who
    /// activates them (`.activated_by(..)`) and by their targets
    /// (`.that_target(..)`).
    ActivationCostIncrease {
        sources: ObjectFilter,
        mana: ManaCost,
        #[serde(default, skip_serializing_if = "is_zero_u32")]
        life: u32,
        /// Other costs it adds ("cost an additional \"Sacrifice a land\" to
        /// activate", rules 118.8, 602.2b), paid by whoever activates it.
        /// Written with `.plus_costs(..)`.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        costs: Vec<Cost>,
        #[serde(default, skip_serializing_if = "WhichAbilities::is_included")]
        abilities: WhichAbilities,
        /// "Abilities ... that target [filter]" (rule 601.2f: determined
        /// after the targets are chosen, 601.2c): once per ability however
        /// many of its targets match; `None` for any ability.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        targeting: Option<ObjectFilter>,
        /// Whose activations it increases ("abilities your opponents
        /// activate", 602.2: relative to this ability's controller); `None`
        /// for anyone's.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        activators: Option<Who>,
        /// "... to activate for each [color] mana symbol in their activation
        /// costs" (rules 107.4, 602.1a): all of it that many times. Written
        /// with `.for_each_symbol(..)`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        per_symbol: Option<crate::mana::Color>,
    },
    /// "[Spells matching the filter] cost an additional [costs] to cast [for
    /// each [color] mana symbol in their mana costs]" (rules 118.8, 601.2f):
    /// costs other than mana, for any caster; the filter is matched as for
    /// `CostIncrease`. With `per_symbol` they're paid that many times (107.4:
    /// a hybrid symbol of that color and another counts), by the card's mana
    /// cost whatever is paid instead of it (118.9c).
    SpellCostsAlso {
        spells: ObjectFilter,
        costs: Vec<Cost>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        per_symbol: Option<crate::mana::Color>,
    },
    /// "Black and/or red permanents and spells are colorless sources of
    /// damage" (rules 609.7, 105.2c): what asks about the source of damage
    /// those objects deal (protection, prevention, replacement effects) finds
    /// it colorless. The objects keep their colors: what asks about the
    /// object itself ("a red spell", targeting) isn't affected.
    ColorlessDamageSources { what: ObjectFilter },
    /// "Your devotion to each color and each combination of colors is
    /// increased by [n]" (rule 700.5a): added once to each devotion count
    /// its controller has. Read from the copiable values of the permanents
    /// they control (700.5a: devotion is calculated after copy effects and
    /// before other effects), so it holds even if the permanent loses its
    /// abilities.
    DevotionModifier(i32),
    /// "You may cast [filter] spells as though they had flash" (702.8; rule
    /// 609.4: only for casting them, they don't gain flash).
    CastAsThoughFlash { spells: ObjectFilter },
    /// "[Spells] [casters] cast may be cast without paying their mana
    /// costs" (rule 118.9: an alternative cost it allows; 601.3: it doesn't
    /// let a card be cast from a zone it couldn't be cast from otherwise).
    /// The spell is judged as it's being cast (601.3b), with `casters`
    /// relative to this ability's controller. On a spell by
    /// `Effect::NextSpellThisTurn` ("the next [filter] spell you cast this
    /// turn can be cast without paying its mana cost", 611.2f), it applies
    /// to that spell as it's cast. With `as_though_flash`, "... without
    /// paying their mana costs and as though they had flash" (rule 601.3c:
    /// a spell cast that way, and only that way, may be cast as though it
    /// had flash). Written with `StaticAbility::cast_without_paying_mana_cost`
    /// / `cast_without_paying_mana_cost_as_though_flash`.
    CastWithoutPayingManaCost {
        spells: ObjectFilter,
        casters: Who,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        as_though_flash: bool,
    },
    /// "You may play/cast [filter cards] [from exile / from the top of your
    /// library / from your hand without paying their mana costs]" while
    /// `condition` holds (rule 601.3 / 305.1); `once_per_type`: one card of
    /// each permanent type each turn.
    MayPlay {
        filter: ObjectFilter,
        cast_only: bool,
        free: bool,
        once_per_type: bool,
        condition: Option<Condition>,
        /// "By [costs] in addition to paying their other costs" (rules
        /// 601.3, 118.8): costs paid for a spell cast with this permission.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        additional_costs: Vec<Cost>,
        /// "If you cast a spell this way, pay life equal to its mana value
        /// rather than pay its mana cost" (rules 118.9, 118.9b): a spell
        /// cast with this permission is cast with
        /// `AlternativeCost::LifeEqualToManaValue`.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        life_for_mana_value: bool,
        /// "If a spell cast this way would be put into a graveyard, exile it
        /// instead" (rules 614.1a, 400.7h).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        exiled_instead_of_graveyard: bool,
    },
    /// "Mana of any type can be spent to cast [filter] spells" (rules 118.14,
    /// 609.4b).
    AnyManaForSpells { spells: ObjectFilter },
    /// "You may spend mana as though it were mana of any color to cast
    /// [filter]" (rule 609.4b), the card judged where it's cast from: it
    /// doesn't pay for {C} (107.4c), unlike `AnyManaForSpells`.
    AnyColorForSpells { spells: ObjectFilter },
    /// "For one spell, you may spend mana as though it were mana of any type
    /// to pay that spell's mana cost" (rules 609.4b, 601.2h; additional
    /// costs are paid as always, an alternative cost isn't the mana cost,
    /// 118.9). Used by the first spell its controller casts with mana that
    /// couldn't pay for it otherwise; given for a while by a resolving
    /// effect, it ends there.
    AnyTypeForOneManaCost,
    /// "As this enters, it becomes your choice of [characteristics]" (rule
    /// 208.2b, a replacement effect 614.1c): the chosen option becomes part
    /// of its copiable values (707.2). With `by_coin_flip`, "as this
    /// enters, flip a coin; heads it enters as [options 0], tails as
    /// [options 1]" (rules 705.1-705.2): its controller flips instead of
    /// choosing; a copy entering flips its own coin, a permanent becoming
    /// a copy later copies the result (707.2).
    AsEntersBecomes {
        options: Vec<crate::effect::CharacteristicChanges>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        by_coin_flip: bool,
    },
    /// "As this enters, pay any amount of life. The amount you pay can't be
    /// more than [max]" (rules 607.2g, 614.12a: linked to the ability
    /// referring to "the life paid as it entered"), `max` computed just
    /// before it enters.
    AsEntersPayLife { max: Amount },
    /// "As this enters or is turned face up, [as-enters ability]" (rules
    /// 708.11, 614.1c): an `AsEntersBecomes` or `EntersAsCopy` whose choice
    /// is made as the permanent enters and again each time it's turned face
    /// up (while it's being turned, before anything triggers). Written with
    /// `StaticAbility::or_as_turned_face_up()`.
    AlsoAsTurnedFaceUp(Box<StaticAbility>),
    /// "Play with the top card of your library revealed" (rule 701.18c:
    /// "play" as in playing the game; 401.6: a
    /// revealed top card that stops being revealed and is revealed again
    /// is a new object).
    PlayWithTopCardRevealed,
    /// "Reveal the first card you draw each turn": a static ability its
    /// controller follows as they draw. Rules 603.11 / 607.2h: the
    /// `Trigger::revealed_this_way` abilities in the same paragraph are linked
    /// to it.
    RevealFirstDrawEachTurn,
    /// "You reveal each card you draw" (rule 701.20a: shown to every
    /// player as it's drawn); given to another player with `ForPlayers`
    /// ("the chosen player reveals each card they draw").
    RevealEachCardDrawn,
    /// "You draw cards from the bottom of your library rather than the top"
    /// (rule 121.1): every card this ability's controller draws. Still
    /// drawing: only which card it is changes.
    DrawFromBottom,
    /// "Counters remain on [this] as it moves to any zone other than
    /// [`except`]" (an exception to rule 122.2): every kind of counter, as
    /// it changes zones with this ability in the zone it leaves (as it last
    /// existed there): they're on the new object it becomes (400.7), and
    /// weren't put on it (122.6).
    CountersRemain {
        except: Vec<crate::target::FilterZone>,
    },
    /// "You may look at [objects matching the filter] any time", for this
    /// ability's controller, the filter judged for them with its source as
    /// "this": an exception to rule 708.5 ("face-down creatures your
    /// opponents control") or to rule 401.2 ("the top card of their
    /// library", as rule 401.5 allows for your own). Saves from before it
    /// covered libraries name it `MayLookAtFaceDown`.
    #[serde(alias = "MayLookAtFaceDown")]
    MayLookAt(ObjectFilter),
    /// "You play with your hand revealed" (rule 701.20a; Telepathy is the
    /// rules' example of it): every player sees the cards in your hand, an
    /// exception to 402.3; given to other players with `ForPlayers` ("your
    /// opponents play with their hands revealed").
    PlayWithHandRevealed,
    /// "You control [player]" (rules 724.1-724.9), said of the player who
    /// has this: they are controlled by the controller of the ability that
    /// gives it (`ForPlayers`: `StaticAbility::controls_player`), who makes
    /// every choice and decision the rules or an object let them make or
    /// tell them to (724.5) and sees what they see (724.4). Only control of
    /// the player changes (724.3), so an action still names the controlled
    /// player; `GameState::decides_for` says who chooses it.
    Controlled,
    /// "Note the mana value of each card as it's put into exile" (rule
    /// 202.3; `mechanics::noted_mana_value`): this permanent keeps the
    /// greatest of this turn, for `Amount::GreatestNotedThisTurn`.
    NotesManaValuesOfExiledCards,
    /// What a card says of its player's commander, which needs one to do
    /// anything (rule 903.3): it does nothing here (`mechanics::partner`).
    IfCommander(CommanderText),
    /// "You control [player] while they're searching their library" (rules
    /// 724.1, 701.23a): `Controlled` from when they start looking at their
    /// library to when they've found the cards (`GameState::searching`).
    ControlledWhileSearching,
    /// "While [player] is searching their library, they exile each card they
    /// find. You may play those cards for as long as they remain exiled, and
    /// you may spend mana as though it were mana of any color to cast them"
    /// (rules 614.1a, 601.3, 609.4b), said of the searching player: "you" is
    /// the controller of the ability that gives it (`ForPlayers`). Every
    /// card found is exiled, in whichever zones they search; the rest of
    /// the searching effect can't find those cards.
    FoundCardsExiled,
    /// "While voting, you get an additional vote", or with `optional` "you
    /// may vote an additional time" (rule 701.38d); each adds one.
    AdditionalVote { optional: bool },
    /// "You choose how [player] votes", said of the player who has this: the
    /// controller of the ability that gives it (`ForPlayers`:
    /// `StaticAbility::chooses_votes_of`) chooses what they vote for.
    VotesChosen,
    /// "You play with [those cards] revealed in your hand" (rule 701.20a):
    /// every player sees the cards in your hand matching the filter.
    PlayWithCardsRevealed(ObjectFilter),
    /// "You may reveal the first card you draw each turn as you draw it"
    /// (rule 121.9: the player sees the card before deciding,
    /// `Decision::RevealDrawn`). The linked `Trigger::revealed_this_way`
    /// triggers on a qualifying card.
    MayRevealFirstDrawEachTurn,
    /// "[Filter] spells can't be cast" (rule 601.3: an effect may prohibit
    /// casting; 101.2: the restriction wins over any permission).
    CantBeCast { spells: ObjectFilter },
    /// "You control enchanted permanent" (layer 2, rule 613.1b).
    GainControlOfAttached,
    /// "The monarch controls enchanted permanent" (layer 2, rules 613.1b,
    /// 726.1): nobody new while there's no monarch.
    MonarchControlsAttached,
    /// "If this card is in your opening hand, you may begin the game with
    /// it on the battlefield" (rule 103.6a), with the terms some cards add:
    /// "if you're not the starting player", "with a luck counter on it",
    /// "if you do, exile a card from your hand" (asked with
    /// `Decision::OpeningHand::exiling_for`). Build it with
    /// `StaticAbility::may_begin_game_on_battlefield()` and its `.with_..`
    /// builders. (Saved before it had terms, it was the unit variant's
    /// name alone, which still reads.)
    MayBeginGameOnBattlefield {
        /// "If you're not the starting player" (rule 103.1).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        not_starting_player: bool,
        /// "With [counters] on it" (rule 122.6: put on it as it begins
        /// the game there).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        counters: Vec<(CounterKind, u32)>,
        /// "If you do, exile [N] card(s) from your hand".
        #[serde(default, skip_serializing_if = "is_zero_u32")]
        exile_from_hand: u32,
    },
    /// "[A card played with this object's `MayPlay`] gains [ability]" (rules
    /// 611.3d / 400.7b: an ability that functions on the battlefield, given
    /// with the permission, stays with the permanent the card becomes for
    /// as long as the effect says; with no duration, for the rest of the
    /// game).
    GrantToPlayedThisWay(Box<Ability>),
    /// "If you do, it [enters ... and] is [characteristics]" on a
    /// permission this object's `MayPlay` gives: the spell the card is cast
    /// as has these changes (The Tomb of Aclazotz's ruling), and so the
    /// permanent it becomes (400.7a); a land has them as it enters (rules
    /// 611.2e, 614.1c), so 614.12 sees them. For as long as it stays there
    /// (400.7).
    #[serde(alias = "PlayedThisWayEntersAs")]
    PlayedThisWayIs(crate::effect::CharacteristicChanges),
    /// "Spells you cast this way cost {N} less to cast" on a permission this
    /// object's `MayPlay` gives (rules 601.2f, 118.7a): only a spell cast by
    /// that permission. Given to a player together with the `MayPlay`
    /// (`Effect::GrantPlayerAbilities`), each such effect is its own
    /// permission, so two of them don't add up.
    PlayedThisWayCostsLess(u32),
    /// "If you cast a spell this way, you may cast it as though it had
    /// flash" (rules 601.3, 702.8a), of a spell cast with a permission this
    /// object's `MayPlay` gives, and only with that one: a spell cast by
    /// another permission, on its own terms (a life payment, 118.9), can't
    /// be.
    CastThisWayAsThoughFlash,
    /// "As this enters, choose a [filter]" (rule 614.12a): the chosen
    /// object's copiable values are noted then (`chosen_copy_values`).
    /// With `then`, an action on the chosen object follows at once, for the
    /// entering permanent's controller with the chosen object as
    /// `Name::CHOSEN` ("as this enters, put a phylactery counter on
    /// an artifact you control", 614.1c); it can't ask for a choice. With
    /// `optional`, "as this enters, you may [choose / return] a [filter]. If
    /// you do, ...": choosing nothing does nothing, `then` included. With a
    /// `count` above 1, "as this enters, you may put two [cards] ... If you
    /// do, ...": exactly that many different objects are chosen, all
    /// `Name::CHOSEN` (no copiable values are noted); with fewer
    /// candidates than that, none can be chosen (rule 118.3 by analogy:
    /// the action can't be done in part). With `any_number`, "as this
    /// enters, you may reveal any number of [cards]" (rule 107.1c): any
    /// number of different candidates, none included, all
    /// `Name::CHOSEN` for `then` (`count` is ignored).
    AsEntersChooseObject {
        filter: ObjectFilter,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        then: Option<Box<Effect>>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        optional: bool,
        #[serde(default = "one", skip_serializing_if = "is_one")]
        count: u32,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        any_number: bool,
    },
    /// "As this enters, [effect]" (rule 614.1c: a replacement effect
    /// performing an action as the permanent enters, before it's on the
    /// battlefield for any "enters" trigger): followed for its controller
    /// with it as "this", after its "as this enters" choices; it can't ask
    /// for a choice ("you lose life equal to your life total").
    AsEntersEffect { effect: Box<Effect> },
    /// "You may pay [cost] rather than pay the echo cost for [filter
    /// permanents]" (rules 702.30a, 118.9): as an echo trigger of a
    /// matching permanent asks its controller, who also controls this,
    /// to pay, `cost` is offered beside the echo cost (`ResolutionCost::
    /// OneOf`); paying it is paying the echo cost ("when its echo cost is
    /// paid" triggers), as paying an alternative cost is paying for the
    /// spell (118.9).
    AlternativeEchoCost {
        filter: ObjectFilter,
        cost: crate::effect::ResolutionCost,
    },
    /// "As this permanent transforms into [this face], [effect]" (rule
    /// 701.27i: applied while it transforms, not afterward), on the face it
    /// transforms into: followed for its controller with it as "this" by
    /// `double_faced::transform`, before "transforms into" triggers
    /// (701.27f). Entering transformed isn't transforming (712.11a). It
    /// can't ask for a choice.
    AsTransformsInto { effect: Box<Effect> },
    /// "As this permanent is turned face up, [effect]" (rule 708.11:
    /// applied while it's turned face up, not afterward): followed for its
    /// controller with it as "this" by `face_down::turn_up` once its
    /// copiable values have reverted, before "when this is turned face up"
    /// triggers (708.8).
    AsTurnedFaceUp { effect: Box<Effect> },
    /// "As this becomes attached to a creature, choose a [filter]" (rules
    /// 701.3a, 614.1c): its controller chooses as it becomes attached, by
    /// whatever attaches it, and the chosen object's copiable values are
    /// noted (`chosen_copy_values`, for `AttachedIsCopyOfChosen`: "a copy
    /// of the last chosen card"). With nothing to choose, the last choice
    /// stays.
    AsBecomesAttachedChooseObject { filter: ObjectFilter },
    /// "Enchanted creature is a copy of the chosen [object]" (a copy effect
    /// from a static ability, layer 1, 613.2a): rule 707.2c: the copiable
    /// values are those the chosen object had when the effect began.
    AttachedIsCopyOfChosen,
    /// "All instances of color words in the text of spells and permanents
    /// are changed to the chosen color word" (rules 612.1-612.2, 613.1c):
    /// the color chosen as this permanent entered. Applied in layer 3
    /// (`engine::text`), so it's read from the permanent's copiable values.
    ColorWordsBecomeChosen,
    /// "If you cast it any time a sorcery couldn't have been cast, [effect
    /// on the permanent it becomes] [at `at`]" alongside its "cast as
    /// though it had flash" (rule 603.7g: a delayed triggered ability the
    /// static ability creates when the player takes that action; its source
    /// is this object, its controller the player who cast it).
    DelayedIfCastWithoutSorceryTiming {
        at: crate::state::DelayedAt,
        effect: Box<crate::effect::Effect>,
    },
    /// "As this enters, exile any number of [filter]" (rule 614.13: a
    /// replacement effect modifying how it enters that moves other
    /// objects). 614.13a: neither it nor anything entering or leaving a zone
    /// with it can be chosen, so nothing is chosen twice. The cards are
    /// exiled with it, for its linked abilities (607.2a). `max`: "exile up
    /// to X" (X for this permanent, the spell's X, 107.3m). `then`: what it does as
    /// it enters with the cards exiled this way (`Name::EXILED`):
    /// "it enters with three +1/+1 counters on it for each card exiled
    /// this way" (614.1c, 122.6a). `min`: "exile an [instant or sorcery
    /// card]" (exactly that many with `max` the same): at least that many,
    /// or as many as there are (609.3).
    AsEntersExile {
        filter: ObjectFilter,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max: Option<crate::effect::Amount>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        min: Option<crate::effect::Amount>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        then: Option<Box<Effect>>,
    },
    /// "You may reveal this card from your opening hand. If you do, at the
    /// beginning of the first upkeep, [effect]" (rule 103.6b: its owner
    /// takes this action before the game begins; the card stays in hand):
    /// revealing it creates a delayed triggered ability (603.7) that
    /// triggers `at` ("at the beginning of the first upkeep", "at the
    /// beginning of your first main phase", "when each opponent casts their
    /// first spell of the game": the next time, as the reveal comes before
    /// the first turn). Build it with
    /// `StaticAbility::may_reveal_from_opening_hand` / `_at`.
    MayRevealFromOpeningHand {
        /// What it does then. Older saves call this field `at_first_upkeep`.
        #[serde(alias = "at_first_upkeep")]
        effect: Box<crate::effect::Effect>,
        /// When it triggers; states saved before it existed read the first
        /// upkeep.
        #[serde(default = "next_upkeep")]
        at: crate::state::DelayedAt,
    },
    /// "You may look at the top card of your library any time" (rule
    /// 401.5): purely informational for a client.
    MayLookAtTopOfLibrary,
    /// "As this permanent enters, choose a [creature type / color / card
    /// name / card type / basic land type]" (rule 614.12a: the choice is
    /// made as it enters). With `look_at_opponents_hand`, an opponent's hand
    /// is looked at first. `among`, if not empty, lists the answers allowed
    /// ("choose Elemental, Elf, Faerie, ...", "a card type other than
    /// creature"), by name. With `among_opponents_hands`, "each opponent
    /// reveals their hand; you choose the name of a [kind] card revealed
    /// this way" (rules 701.20a, 614.12a): the names allowed are those of
    /// the revealed cards of the kind (with none, nothing is chosen).
    AsEntersChoose {
        kind: EnterChoiceKind,
        look_at_opponents_hand: bool,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        among: Vec<String>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        among_opponents_hands: bool,
        /// "An opponent chooses" (rule 614.12a), not its controller.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        by_opponent: bool,
        /// "Choose two abilities from among first strike, vigilance, and
        /// lifelink" (rules 607.2d, 614.12a), for `EnterChoiceKind::
        /// AnchorWord`: what each option chooses, a permanent's abilities
        /// under `Condition::AnchorWordChosen` having the effect. Built with
        /// `Ability::as_enters_choose_abilities`.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        abilities: Vec<Vec<Keyword>>,
    },
    /// "As this enters, choose a card type shared among two [of these]"
    /// (rules 614.12a, 205.2a): as `AsEntersChoose` of a card type, among
    /// those at least two objects matching `of` have, as it enters (with
    /// none, nothing is chosen; with one, it's that one).
    AsEntersChooseSharedCardType { of: ObjectFilter },
    /// "As this Equipment becomes attached to [an object matching `to`],
    /// choose a [color]" (rules 701.3a, 607.2d): its controller chooses each
    /// time it becomes attached to one, however it does, and before it is
    /// (the choice can't be responded to); "the last chosen color" is read
    /// as what an "as this enters" choice named (`chosen_color`). Attaching
    /// it to what it's already attached to does nothing (701.3b).
    AsBecomesAttachedChoose {
        to: ObjectFilter,
        kind: EnterChoiceKind,
    },
    /// "You may have this permanent enter as a copy of [an object matching
    /// `of`], except [exceptions]. When you do, [then]" (rules 614.1c, 707.5):
    /// a replacement effect applied as it enters, before any other "as this
    /// enters" choice (707.6). The copied values, with the exceptions
    /// (707.9b), become its copiable values (613.2a); `then` is a reflexive
    /// trigger (603.12) whose `Objects::Triggering` is the copied object.
    EntersAsCopy {
        of: ObjectFilter,
        except: CopyExceptions,
        then: Option<Box<Effect>>,
    },
    /// "You may exert this creature as it attacks" (rule 701.43d): an
    /// optional cost to attack (508.1g) of the creature that has it, named
    /// in the declaration (`GameAction::DeclareAttackers::exert`); its
    /// linked "when you do" (607.2h) is `Trigger::exerted_as_it_attacks`.
    /// With a condition ("if this creature hasn't been exerted this turn")
    /// it's inside `Conditional` (`mechanics::exert`).
    MayExertAsItAttacks,
    /// "This permanent enters under the control of [the player chosen as it
    /// enters]" (rules 614.1c, 614.12, 110.2: a replacement effect on how
    /// it enters): with `Ability::as_enters_choose(EnterChoiceKind::Opponent)`,
    /// "an opponent of your choice".
    EntersUnderChosenPlayersControl,
    /// "You don't lose the game for having 0 or less life" (rule 101.1: an
    /// exception to the state-based action of 704.5a only; the others, and
    /// an effect saying you lose, still apply).
    NoLossForZeroLife,
    /// "All morph costs cost {N} more" (rules 702.37a, 118.7): turning a
    /// permanent face up for its morph cost, megamorph included (702.37b),
    /// whoever does it; not casting it face down.
    MorphCostIncrease(u32),
    /// "[Ability]. [Player] may [pay costs] for that player to ignore this
    /// effect until end of turn" (rule 116.2d, a special action): `ability`
    /// functions while `who` doesn't ignore its source. `who` is the one
    /// player it affects: the enchanted creature's controller, or "you" or
    /// an opponent in an ability about that player; "any player may pay"
    /// (`EachPlayer`) has each ignore it for themselves
    /// (`GameState::player_cant`). For abilities read
    /// through `GameState::active_statics` (restrictions, "can't"s), not
    /// ones the layers apply. All of a source's such abilities are one
    /// effect, ignored together.
    MayIgnore {
        ability: Box<StaticAbility>,
        who: crate::effect::PlayerRef,
        costs: Vec<Cost>,
    },
    /// "Permanents can't phase in" (rules 702.26a, 702.26c, 101.2: while
    /// it functions, phased-out permanents stay phased out in their
    /// controllers' untap steps).
    PermanentsCantPhaseIn,
    /// "As an additional cost to cast [spells], you may pay N life. Those
    /// spells cost [mana] less to cast if you paid life this way. This
    /// effect reduces only the amount of [color] mana you pay" (rules 118.8
    /// / 601.2b: an optional additional cost of the spells this ability's
    /// controller casts matching `spells`, chosen with
    /// `AdditionalCost::LifeForReduction` naming this permanent; 601.2f /
    /// 118.7: paying it reduces the total cost by `mana`'s colored symbols
    /// only, never generic mana). Each such permanent offers its own,
    /// paid separately.
    OptionalLifeForReduction {
        spells: ObjectFilter,
        life: u32,
        mana: ManaCost,
    },
    /// "As an additional cost to cast [spells], you may pay any amount of
    /// mana. If you do, that [permanent] enters with that many additional
    /// [counter] counters on it" (rules 118.8 / 601.2b: an optional
    /// additional cost of the spells this ability's controller casts
    /// matching `spells`, any amount of generic mana announced as it's
    /// cast, chosen with `AdditionalCost::ManaForCounters` naming this
    /// permanent; 601.2f: added to the total cost; 614.1c / 122.6: the
    /// permanent the spell becomes enters with that many counters, while
    /// this ability still applies, 611.3a). Each such permanent offers its
    /// own, paid separately.
    OptionalManaForCounters {
        spells: ObjectFilter,
        counter: crate::object::CounterKind,
    },
    /// "Players can't pay life or sacrifice nonland permanents to cast
    /// spells or activate abilities" (rules 101.2, 118.3, 119.4b): with
    /// `life`, no nonzero amount of life can be paid as part of the total
    /// cost of a spell or an activated ability; with `sacrifice`, no
    /// permanent matching it (as it last existed, 603.10a) can be
    /// sacrificed to pay one; `mana_abilities`: mana abilities' costs too
    /// (605.1a; otherwise only abilities that aren't mana abilities).
    /// Phyrexian mana is a life cost too, paid with life (107.4f). Paying
    /// 0 life still works (119.4b), and costs paid as an effect
    /// resolves aren't affected. Build it with
    /// `StaticAbility::players_cant_pay_for_costs`.
    PlayersCantPayForCosts {
        life: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        sacrifice: Option<ObjectFilter>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        mana_abilities: bool,
    },
    /// "Players can't cast spells from [zones matching the filter]"
    /// (rule 101.2: a restriction wins over a permission).
    /// With `casters`, only those players ("other players can't cast spells
    /// from their graveyards"). Written with `StaticAbility::cant_cast_from`
    /// / `cant_cast_from_by`.
    CantCastFrom {
        filter: ObjectFilter,
        #[serde(default = "Who::any", skip_serializing_if = "Who::is_any")]
        casters: Who,
    },
    /// "You may play lands and cast spells from other players' graveyards as
    /// though those cards were in your graveyard" (rules 609.4, 601.3,
    /// 305.1): whatever lets this ability's controller play a card from
    /// their own graveyard (flashback, "you may cast this card from your
    /// graveyard", "you may play lands from your graveyard") does so for a
    /// card in another player's. It lets them do nothing else with it (its
    /// other abilities are still its owner's to activate).
    PlayFromOtherGraveyardsAsYours,
    /// "If this card is in a graveyard, effects from spells named [name]
    /// count it as a card named [name]" (rule 201.2): only what such a spell
    /// asks about the name of a card in a graveyard; for anything else its
    /// name is its own.
    CountedAsNamed { name: String },
    /// An ability that functions while cards are drafted (rule 905.2: "draft
    /// this card face up", "note its name") or before the game begins (rule
    /// 607.2n: "before you shuffle your deck to start the game"), or that only
    /// reads what was noted then. Our games don't begin with a draft, so it
    /// does nothing, but the object has it: it isn't one "with no
    /// abilities" (rule 113.1).
    RefersToTheDraft,
    /// "You have no maximum hand size" (rule 402.2).
    NoMaximumHandSize,
    /// "You may look at an additional N cards each time you surveil"
    /// (rule 701.25a): its controller's surveils look at N more cards (the
    /// surveil is still the number printed: "whenever you surveil" and
    /// "surveil N" read it). The "may" is no choice the engine asks:
    /// looking at more cards only widens the surveil's outcomes (the extra
    /// cards may all go back on top in their order), so the cards are
    /// always looked at. Written with
    /// `StaticAbility::surveil_looks_at_additional(n)`.
    SurveilLooksAtAdditional { count: u32 },
    /// "You have [shroud / hexproof / hexproof from X / protection from
    /// X]": a keyword ability its controller has (rule 113.1b). Rules
    /// 702.18a (shroud: no spell or ability can target you), 702.11c
    /// (hexproof: your opponents' can't), 702.11d (hexproof from [quality]:
    /// your opponents' [quality] spells and abilities from [quality]
    /// sources can't), 702.16b / 702.16e (protection: spells and abilities
    /// from sources of that quality can't target you, and their damage to
    /// you is prevented). A filter's "this" is the object with this static
    /// ability ("protection from the chosen card name").
    YouHave(Box<Ability>),
    /// "Your opponents and creatures your opponents control with hexproof
    /// can be the targets of spells and abilities you control as though
    /// they didn't have hexproof" (rule 702.11e: "hexproof from" abilities
    /// included): for players `players` describes and objects matching
    /// `objects`, both relative to this ability's controller.
    TargetAsThoughNoHexproof { players: Who, objects: ObjectFilter },
    /// "[Permanents] can be the target of spells and abilities [players]
    /// control as though [they] didn't have shroud" (rules 609.4, 702.18a),
    /// for this ability's controller, objects matching `objects` for them.
    TargetAsThoughNoShroud { objects: ObjectFilter },
    /// "While [an opponent] is choosing targets as part of casting a spell
    /// they control or activating an ability they control, that player must
    /// choose at least one [filter] if able" (rule 601.2c, and 602.2b: the
    /// targets are chosen so that as many such effects as possible are
    /// obeyed). Triggered abilities, copies and changed targets aren't
    /// affected; the number of targets is announced first, so it makes
    /// nobody choose more of them. Both relative to this ability's
    /// controller.
    MustTargetIfAble { players: Who, what: ObjectFilter },
    /// "[Filter] can't be the target of [`spells`] spells [or abilities
    /// from `abilities` sources]" (rules 115.1, 601.2c / 602.2b / 603.3d:
    /// a target must be one the rules and effects allow; 101.2: the
    /// restriction wins). Unlike hexproof it holds against every player's
    /// spells, and losing hexproof doesn't remove it. `spells` is matched
    /// against the targeting spell, `abilities` against the source of the
    /// targeting ability (`None`: abilities aren't restricted), both for
    /// this ability's controller with its source as "this" ("spells your
    /// opponents control", "enchanted creature").
    CantBeTargeted {
        filter: ObjectFilter,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        spells: Option<ObjectFilter>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        abilities: Option<ObjectFilter>,
    },
    /// "[Players and] [permanents] can't be the targets of spells or
    /// activated abilities" (rules 115.1a, 115.1c): `what` (and `players`,
    /// relative to this ability's controller); triggered abilities still
    /// may (115.1d).
    NotTargetedBySpellsOrActivatedAbilities {
        what: ObjectFilter,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        players: Option<Who>,
    },
    /// "[Filter] can't be enchanted by [`by`] Auras" ("can't be enchanted by
    /// other Auras"): rule 303.4c, one of the "other applicable effects"
    /// on what an Aura may enchant. Such an Aura spell can't target it
    /// (303.4a), an Aura can't become attached to it (701.3a, 303.4f), and
    /// one attached to it goes to its owner's graveyard (704.5m). Both
    /// filters are judged for this ability's controller with its source as
    /// "this" ("enchanted land", "other Auras"). With `keeps_attached`,
    /// "this effect doesn't remove Auras already attached".
    CantBeEnchanted {
        filter: ObjectFilter,
        by: ObjectFilter,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        keeps_attached: bool,
    },
    /// "[Players] can't gain control of [filter]" (rules 101.2, 613.1b): an
    /// effect that would give one of them control of such a permanent
    /// another player controls doesn't.
    CantGainControl { what: ObjectFilter, who: Who },
    /// "You can't choose [anything but `allowed`] as this spell's target as
    /// you cast it" (rule 601.2c: a restriction on the targets announced
    /// while casting it; once cast, only its target requirements are
    /// checked, 608.2b). Judged for its caster.
    CastTargetRestriction { allowed: ObjectFilter },
    /// "This permanent can't have more than N [kind] counters on it" (rule
    /// 122.4: the excess is removed as a state-based action, 704.5r).
    MaxCounters { counter: CounterKind, max: u32 },
    /// "[Filter] can't be the target of spells that can target only
    /// [subtype]s or of abilities that can target only [subtype]s" (rules
    /// 115.1, 601.2c, 602.2b): those whose every target, in every mode
    /// (700.2), has to have the subtype.
    CantBeTargetedByWhatTargetsOnly {
        filter: ObjectFilter,
        subtype: String,
    },
    /// "Attacking doesn't cause [filter] to tap" (an exception to rule
    /// 508.1f), for creatures its controller attacks with.
    AttackingDoesntTap { filter: ObjectFilter },
    /// "If this [permanent] leaves the battlefield, this effect continues
    /// until end of turn" (an exception to rule 611.3b): `effect`, that of
    /// another of its static abilities, goes on for its last controller.
    ContinuesUntilEndOfTurn { effect: Box<StaticAbility> },
    /// "[Filter] lose [keyword] and can't have or gain [keyword]" (rule
    /// 113.11).
    CantHaveKeyword {
        filter: ObjectFilter,
        keyword: Keyword,
    },
    /// "[Filter planeswalkers] aren't put into their owners' graveyards for
    /// having 0 loyalty": an exception to the state-based action of rule
    /// 704.5i.
    NotPutIntoGraveyardForZeroLoyalty { filter: ObjectFilter },
    /// "If this creature's power is negative, it assigns combat damage as
    /// though its power were positive": an exception to rule 510.1a (it
    /// assigns combat damage equal to the absolute value of its power).
    AssignsCombatDamageAsThoughPowerPositive,
    /// "You choose [which creatures block and] how [creatures your opponents
    /// control] block" (rule 509.1): this ability's controller declares the
    /// blockers of each defending player who is their opponent (the latest
    /// such effect's player, if several). The declaration must still be
    /// legal (509.1a-c), and a cost to block stays the defending player's to
    /// pay or refuse (509.1d-f).
    ChoosesOpponentsBlocks,
    /// "While you're searching your library, you may cast this card from
    /// your library" (rules 113.6, 608.2g): works in its owner's library.
    CastWhileSearchingLibrary,
    /// "Instead of declaring blockers, each defending player chooses any
    /// number of creatures they control and divides them into ... piles ...
    /// Assign each pile to a different one of those attacking creatures at
    /// random" (an exception to rule 509.1). Written with
    /// `Effect::this_turn_only`.
    BlockersInRandomPiles,
    /// "You choose which creatures attack" (rule 508.1a), of an opponent's
    /// creatures: they still choose what each attacks and pay any costs.
    /// Written with `Effect::this_turn_only`.
    ChoosesOpponentsAttackers,
    /// "The attacking player chooses how each creature blocks each combat"
    /// (rule 509.1): as `ChoosesOpponentsBlocks`, but for the active player,
    /// whoever controls this ability.
    AttackingPlayerChoosesBlocks,
    /// "[Players / You] skip [their / your] [step]" (rules 614.1b, 614.10):
    /// the step is replaced with nothing.
    SkipStep { who: Who, step: crate::turn::Step },
    /// "You may choose not to untap [this permanent] during your untap
    /// step" (rule 502.3: the active player determines which permanents
    /// untap; `Decision::UntapStep`).
    MayChooseNotToUntap,
    /// "[Who] can't untap more than N [filter permanents] during their
    /// untap steps" (rule 502.3): the active player chooses which of them
    /// untap. `who` is relative to this ability's controller (`Any`:
    /// "players").
    UntapLimit {
        who: Who,
        filter: ObjectFilter,
        max: u32,
    },
    /// "[Who] chooses [one of `types`] during their untap step. That player
    /// can untap only permanents of the chosen type this step" (rule
    /// 502.3; the choice is part of `Decision::UntapStep`).
    UntapOnlyChosenType {
        who: Who,
        types: Vec<crate::card::CardType>,
    },
    /// "If you would begin your turn, you may skip that turn instead. If you
    /// do, [then]" (rules 614.10, 614.10b: `then` is the first thing that
    /// happens in the next turn that actually occurs); "while this is
    /// tapped" is a condition on it (`Ability::as_long_as`).
    MaySkipTurn { then: Box<crate::effect::Effect> },
    /// "This Equipment can be attached only to [filter]" (rules 301.5c,
    /// 701.3a-b, 704.5n): attaching it to anything else does nothing, and
    /// once what it's attached to stops matching it becomes unattached.
    AttachOnlyTo(ObjectFilter),
    /// "If a player would begin an extra turn, that player skips that turn
    /// instead" (rules 500.7, 614.1b, 614.10): every player's extra turns
    /// are skipped as they would begin; a skipped turn never begins.
    /// "If an opponent would ..." is this `ForPlayers` of opponents.
    SkipExtraTurns,
    /// On an instant or sorcery spell: "put [it] into your hand instead of
    /// into your graveyard as it resolves" (rules 608.2n, 614.1a): its owner
    /// puts the card into their hand as it finishes resolving; a spell that
    /// doesn't resolve (countered, 701.6a) still goes to the graveyard.
    /// Usually granted to "the next [spell] you cast this turn"
    /// (`Effect::NextSpellThisTurn`, 611.2f).
    ToHandAsItResolves,
    /// "If you would begin your [step], you may skip that step instead. If
    /// you do, [then]" (rules 614.10, 614.10b: `then` is the first thing
    /// that happens in the next step or phase that actually occurs).
    MaySkipStep {
        step: crate::turn::Step,
        then: Box<crate::effect::Effect>,
    },
    /// "You may activate loyalty abilities of [filter permanents] you
    /// control on any player's turn any time you could cast an instant"
    /// (an exception to rule 606.3's timing; the once-each-turn limit
    /// still applies).
    LoyaltyAbilitiesAtInstantSpeed { filter: ObjectFilter },
    /// "You may activate the loyalty abilities of [filter permanents]
    /// [`times`] times each turn rather than only once" (an exception to
    /// rule 606.3's once each turn). Several don't add up: the highest
    /// counts. A player has it until end of turn from "... twice this turn"
    /// (`Effect::GrantPlayerAbilities`, 611.2c: it covers permanents that
    /// come under their control later).
    LoyaltyActivationsEachTurn { filter: ObjectFilter, times: u32 },
    /// "For each [filter permanent] you control, you may activate one of
    /// its loyalty abilities once this turn as though none of its loyalty
    /// abilities have been activated this turn" (an exception to rule
    /// 606.3): one more loyalty activation of each, on top of the limit.
    /// Unlike `LoyaltyActivationsEachTurn` each instance adds one. A player
    /// has it until end of turn (`Effect::GrantPlayerAbilities`, 611.2c: it
    /// covers permanents that come under their control later).
    AdditionalLoyaltyActivation { filter: ObjectFilter },
    /// "[Filter creatures] can attack as though they didn't have defender"
    /// (rules 609.4, 702.3b).
    AttackAsThoughNoDefender { filter: ObjectFilter },
    /// "[Filter creatures] can attack [players who ...] as though they didn't
    /// have defender" (rules 609.4, 702.3b, 508.1b): only a player, not a
    /// planeswalker or battle, for whom the condition holds, that player
    /// being "you" in it, as in `Restriction::CantAttackPlayerUnless`.
    AttackPlayersAsThoughNoDefender {
        filter: ObjectFilter,
        players: crate::effect::Condition,
    },
    /// "Tapped creatures [matching the filter] can block as though they were
    /// untapped" (rules 509.1a, 609.4): only their being tapped is
    /// overlooked; whatever else stops them blocking still does.
    BlockAsThoughUntapped { filter: ObjectFilter },
    /// "You may activate abilities of [filter creatures] you control as
    /// though those creatures had haste" (rules 302.6, 602.5a: their {T}
    /// and {Q} abilities ignore summoning sickness; attacking doesn't).
    ActivateAsThoughHaste { filter: ObjectFilter },
    /// "[Filter creatures] can attack as though [they] had haste" (rules
    /// 302.6, 702.10b): attacking ignores summoning sickness; their {T}
    /// and {Q} abilities don't. With `defending`, only when attacking those
    /// players (relative to this ability's controller) and planeswalkers
    /// they control ("can attack your opponents and planeswalkers your
    /// opponents control as though those creatures had haste", 508.1b).
    AttackAsThoughHaste {
        filter: ObjectFilter,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        defending: Option<Who>,
    },
    /// "[Filter creatures] assign combat damage equal to their toughness
    /// rather than their power" (an exception to rule 510.1a).
    AssignCombatDamageByToughness { filter: ObjectFilter },
    /// "Lethal damage dealt to [filter creatures] is determined by their
    /// power rather than their toughness" (rules 120.6, 704.5g, 702.19b):
    /// wherever lethal damage is checked, power stands for toughness; a
    /// creature with 0 or less power needs at least 1 damage (ruling).
    LethalDamageByPower { filter: ObjectFilter },
    /// "You may have [filter creatures] assign [their] combat damage as
    /// though [they] weren't blocked" (an exception to rule 510.1c): a
    /// blocked attacker's controller may assign all its combat damage to
    /// the player or planeswalker it's attacking instead
    /// (`Decision::AssignCombatDamage::as_though_unblocked`). With `forced`
    /// the choice was made once, as the effect began ("you may have
    /// creatures you control assign their combat damage this turn as though
    /// they weren't blocked", chosen on resolution): every blocked matching
    /// attacker then assigns all its combat damage that way, and none to
    /// its blockers. Written with `StaticAbility::as_though_unblocked` /
    /// `as_though_unblocked_forced`.
    AssignCombatDamageAsThoughUnblocked {
        filter: ObjectFilter,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        forced: bool,
    },
    /// "You may assign [filter creatures'] combat damage divided as you
    /// choose among defending player and/or any number of creatures they
    /// control" (an exception to rules 510.1b-c): an attacker's controller
    /// may, blocked or not (`Decision::AssignCombatDamage::divided_among`),
    /// unless it would assign no combat damage (blocked with no creature
    /// blocking it now and no trample, 510.1c, or attacking nothing any
    /// more, 506.4c).
    DivideCombatDamageAmongDefenders { filter: ObjectFilter },
    /// "If [filter creature] is unblocked, you may have it assign its combat
    /// damage to a creature defending player controls" (an exception to rule
    /// 510.1b): all of it, to one creature
    /// (`Decision::AssignCombatDamage::undivided`).
    AssignUnblockedDamageToACreature { filter: ObjectFilter },
    /// "You may tap [filter permanents] for mana", ones others control
    /// (rules 602.2 / 602.1b, 106.12): "you" may activate their mana
    /// abilities with {T} in the cost as though you controlled them, and so
    /// pay the costs, make the choices and get the mana (602.2a, 109.5). With
    /// `spells_only`, "spend this mana only to cast spells" (106.6).
    TapForMana {
        filter: ObjectFilter,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        spells_only: bool,
    },
    /// "Rather than the attacking player, you assign the combat damage of
    /// each creature attacking you" (an exception to rule 510.1): its
    /// controller answers `Decision::AssignCombatDamage` for them. What a
    /// creature's own controller "may" do with its damage stays theirs
    /// (109.5; `EffectChoice::AssignItsDamageYourself`).
    AssignCombatDamageOfYourAttackers,
    /// What [filter creatures] count for when tapped to pay these costs
    /// (rule 609.4: "as though"; each applies only to the costs named):
    /// "[they] crew Vehicles and saddle Mounts using [their] toughness
    /// rather than [their] power" / "station permanents using their
    /// toughness" (`using_toughness`, rule 702.184c), "[they] saddle Mounts
    /// and crew Vehicles as though [their] power were N greater"
    /// (`power_bonus`), "as though [their] power were tripled"
    /// (`power_times`). Rule 609.4a: several apply together (toughness,
    /// then each multiple, then each bonus). Built with
    /// `StaticAbility::crews_and_saddles_using_toughness`,
    /// `crews_and_saddles_as_though_power_greater`,
    /// `stations_and_crews_as_though_power_multiplied` and
    /// `stations_using_toughness`. Saved before it covered crew and saddle,
    /// it was `StationsUsingToughness { filter }`, which still loads as the
    /// station-using-toughness form.
    #[serde(alias = "StationsUsingToughness")]
    CountsForTapCosts {
        filter: ObjectFilter,
        #[serde(default = "TapCost::station_only")]
        costs: Vec<TapCost>,
        #[serde(default = "yes")]
        using_toughness: bool,
        #[serde(default)]
        power_bonus: i32,
        #[serde(default = "one", skip_serializing_if = "is_one")]
        power_times: u32,
    },
    /// "You don't lose unspent [type] mana as steps and phases end" (rule
    /// 106.4: an exception to the pool emptying), for mana of this type, or
    /// all mana with `None`; for the players `who` names relative to its
    /// controller ("players don't lose unspent mana": `Any`).
    KeepUnspentMana {
        mana: Option<crate::mana::ManaType>,
        #[serde(default = "Who::you", skip_serializing_if = "Who::is_you")]
        who: Who,
    },
    /// "[A player] losing unspent mana causes that player to lose that much
    /// life" (rule 106.4), as a step or phase ends or by an effect: at the
    /// same time, and once however many abilities say so. Mana that becomes
    /// another type instead isn't lost.
    UnspentManaCostsLife { who: Who },
    /// These events can't happen (rules 101.2, 614.17): "[who] can't gain
    /// life", "[filter] spells can't be countered", "[filter] can't enter
    /// the battlefield". Judged before what would replace the event: one
    /// that can't happen isn't replaced (614.17a), nor offered as a choice or
    /// a cost (614.17b). Several where one sentence forbids several ("your
    /// life total can't change": neither gained nor lost, 119.7-119.8).
    /// Written with its builders (`StaticAbility::cant_gain_life(..)`, ...).
    Cant(Vec<ProposedEvent>),
    /// "[Combat] damage [by `from` sources] [to `to` permanents] can't be
    /// prevented [or dealt instead to another permanent or player]" (rules
    /// 615.12: prevention effects still apply but prevent none of it; 120.2a;
    /// 101.2, 614.9). The filters are judged as the damage would be dealt;
    /// `None`: any source, anything. Written with
    /// `StaticAbility::damage_cant_be_prevented()`,
    /// `combat_damage_cant_be_prevented()`,
    /// `combat_damage_from_cant_be_prevented(..)`,
    /// `damage_from_cant_be_prevented(..)`.
    DamageCantBePrevented {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        from: Option<ObjectFilter>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        to: Option<ObjectFilter>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        combat_only: bool,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        or_redirected: bool,
    },
    /// "All damage [dealt by `from` sources] is dealt as though its source
    /// had [keyword]" (rules 120.3, 702.80a: "as though it had wither",
    /// damage to a creature becomes -1/-1 counters, 120.3d): the damage
    /// results read the keyword as the source's own (wither, infect,
    /// deathtouch, lifelink), without the source gaining it. `from`, judged
    /// for this ability's controller as the damage is dealt; `None`: every
    /// source. `to`: only damage dealt to that player (rule 702.90b: "all
    /// damage is dealt to you as though its source had infect"), judged for
    /// this ability's controller; `None`: damage to anything.
    DamageDealtAsThoughSourceHad {
        keyword: Keyword,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        from: Option<ObjectFilter>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        to: Option<Who>,
    },
    /// "The legend rule doesn't apply to [filter permanents]" (rule 704.5j:
    /// they're left out when the rule looks for legendary permanents with
    /// the same name), the filter judged for this ability's controller.
    LegendRuleDoesntApply { filter: ObjectFilter },
    /// "Each power-up ability of permanents you control can be activated an
    /// additional time" (rule 702.193a: an exception to "activate this
    /// ability only once").
    PowerUpAdditionalActivation,
    /// "Unlock costs you pay cost {amount} less" (rules 116.2m / 709.5e:
    /// an unlock cost; 118.7a: a reduction of its generic mana, never
    /// below {0}), for the controller's unlocks.
    UnlockCostReduction { amount: u32 },
    /// "As long as the top card of your graveyard is a [filter] card, this
    /// permanent has the full text of that card and has the text [with]"
    /// (rules 612.6, 613.1c, 404.2): that card's name, mana cost, colors,
    /// types, abilities, power and toughness, with these abilities after
    /// them. A text change (layer 3): later ones apply to the new text, and
    /// the permanent's copiable values stay its own (707.2).
    HasFullTextOfTopGraveyardCard {
        filter: ObjectFilter,
        with: Vec<Ability>,
    },
    /// "Buyback costs cost {amount} less" (rules 702.27a, 118.7a): the
    /// generic mana in the buyback cost of each spell, whoever casts it,
    /// never below {0} and never the rest of what the spell costs.
    BuybackCostReduction { amount: u32 },
    /// "[Blitz] costs you pay cost {amount} less" (rules 118.7a, 118.9): the
    /// generic mana in the cost of each spell its controller casts for that
    /// keyword's alternative cost, never below {0} and never the rest of
    /// what the spell costs.
    AlternativeCostReduction {
        cost: crate::action::AlternativeCost,
        amount: Amount,
    },
    /// "[Power-up / Exhaust] abilities of [filter permanents] cost {amount}
    /// less to activate" / "ninjutsu abilities you activate cost {1} less
    /// to activate" (rules 702.193a / 702.177a / 702.49a, 602.2b, 118.7a: a
    /// reduction of the generic mana in the cost), for the controller's
    /// activations, the filter judged with each ability's source as the
    /// object ("of other permanents you control"; a card in hand for
    /// ninjutsu: `ObjectFilter::in_zone(FilterZone::Any)`). Saved before exhaust as
    /// `PowerUpCostsLess`, which loads as power-up's.
    #[serde(alias = "PowerUpCostsLess")]
    KeywordAbilitiesCostLess {
        #[serde(default)]
        keyword: ActivatedKeyword,
        filter: ObjectFilter,
        amount: u32,
        /// "... for each [filter permanent] you control": `amount` times
        /// the number of matching objects (judged for this ability's
        /// controller); `None`: `amount` once.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        for_each: Option<ObjectFilter>,
    },
    /// "[Filter permanents] can [keyword] twice during each of your turns
    /// rather than once" (rule 602.5b: an exception to "activate only once
    /// each turn"): their `keyword` abilities with that restriction may be
    /// activated `times` times each turn (with a `Conditional` "during
    /// your turn" around it).
    KeywordAbilitiesMoreTimesEachTurn {
        keyword: ActivatedKeyword,
        filter: ObjectFilter,
        times: u32,
    },
    /// "During your turn, as long as you haven't activated an exhaust
    /// ability this turn, you may activate exhaust abilities as though they
    /// haven't been activated": the controller may activate their `keyword`
    /// abilities that say "activate only once" again (rule 702.177a's
    /// "activate only once" is what it lifts). The condition is a
    /// `StaticAbility::Conditional` around it; rule 702.177b ("haven't
    /// begun to activate") is judged by `mechanics::exhaust`.
    ActivateAsThoughNotActivated { keyword: ActivatedKeyword },
    /// "Foretelling cards from your hand costs {N} less and can be done on
    /// any player's turn" (rules 702.143a, 116.2h, 118.7a): for this
    /// ability's controller, the {2} foretelling costs is reduced by
    /// `costs_less` (never below {0}), and with `any_turn` they may
    /// foretell whenever they have priority.
    Foretelling {
        costs_less: u32,
        any_turn: bool,
        /// "The first card you foretell each turn costs {0} to foretell".
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        first_free: bool,
    },
    /// Storied (rule 702.195a): "Any time you control three or more
    /// permanents that are artifacts, Sagas, and/or legendary and you don't
    /// have an enduring story, you have an enduring story for the rest of
    /// the game" (`mechanics::storied`).
    Storied,
    /// Ascend on a permanent (rule 702.131b): "Any time you control ten or
    /// more permanents and you don't have the city's blessing, you get the
    /// city's blessing for the rest of the game" (`mechanics::ascend`).
    Ascend,
    /// Tribute N (rule 702.104a): "As this creature enters, choose an
    /// opponent. That player may put an additional N +1/+1 counters on it
    /// as it enters" (`mechanics::tribute`).
    Tribute(u32),
    /// Riot (rule 702.136a): "You may have this permanent enter with an
    /// additional +1/+1 counter on it. If you don't, it gains haste."
    /// Answered as an "as this enters" choice (`EnterChoiceKind::Riot`),
    /// once for each instance (702.136b), granted ones included
    /// (`mechanics::riot`).
    Riot,
    /// Unleash's first ability (rule 702.98a): "You may have this permanent
    /// enter with an additional +1/+1 counter on it." Answered as an "as
    /// this enters" choice (`EnterChoiceKind::Unleash`), once for each
    /// instance (`mechanics::unleash`).
    Unleash,
    /// "This creature enters with your choice of a [A] counter or a [B]
    /// counter on it" / "your choice of two different counters on it from
    /// among [A], [B] and [C]" (rules 614.1c, 614.12, 122.1b): `count`
    /// different kinds among `options`, each chosen as it enters
    /// (`EnterChoiceKind::Counter`). Built with
    /// `Ability::enters_with_counter_choice`. With `repeats`, "for each
    /// [thing], your choice of a [A] or [B] counter": a kind may be chosen
    /// again.
    EntersWithCounterChoice {
        options: Vec<crate::object::CounterKind>,
        #[serde(deserialize_with = "crate::effect::amount_or_number")]
        count: Amount,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        repeats: bool,
    },
    /// Amplify N (rule 702.38a): "As this object enters, reveal any number
    /// of cards from your hand that share a creature type with it. This
    /// permanent enters with N +1/+1 counters on it for each card revealed
    /// this way" (`mechanics::amplify`), once for each instance (702.38b).
    Amplify(u32),
    /// "If this would enter, [sacrifice / discard] `count` [`filter`]
    /// instead. If you do, put it onto the battlefield. If you don't, put it
    /// into its owner's graveyard" (rule 614.1a; "you may", with
    /// `optional`; `mechanics::enters_only_if`). Written with
    /// `Ability::enters_only_if_you_sacrifice` and
    /// `enters_only_if_you_may_discard`.
    EntersOnlyIf {
        action: EntryAction,
        filter: ObjectFilter,
        #[serde(deserialize_with = "crate::effect::amount_or_number")]
        count: Amount,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        optional: bool,
    },
    /// "As this enters, sacrifice any number of [filter]" (rules 614.1c,
    /// 614.13: `Decision::EnterSacrificing`, `mechanics::devour`). What was
    /// sacrificed is remembered (`Quantity::Devoured`).
    /// `counters_each`: "it enters with that many +1/+1 counters on it":
    /// that many for each. `becomes_their_total`: "this creature's power
    /// becomes the total power of those creatures and its toughness becomes
    /// their total toughness", as each last existed, part of its copiable
    /// values from then on (613.2a, 707.2).
    AsEntersSacrifice {
        filter: ObjectFilter,
        #[serde(default, skip_serializing_if = "is_zero_u32")]
        counters_each: u32,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        becomes_their_total: bool,
    },
    /// Devour [quality] N (rules 702.82a, 702.82c): "As this object enters,
    /// you may sacrifice any number of [quality] permanents. This permanent
    /// enters with N +1/+1 counters on it for each permanent sacrificed this
    /// way" (`Decision::EnterSacrificing`, `mechanics::devour`).
    Devour { filter: ObjectFilter, per: u32 },
    /// "[Filter permanents] entering the battlefield don't cause abilities
    /// to trigger" (rules 603.6a / 101.1: the effect overrides the check
    /// of that event against every trigger condition, 603.2). Replacement
    /// effects on how they enter still apply (603.6d). Build it with
    /// `StaticAbility::entering_doesnt_trigger(..)`.
    EnteringDoesntTrigger {
        filter: ObjectFilter,
        /// "... don't cause abilities of [sources] to trigger": only the
        /// triggered abilities of permanents matching it (judged for this
        /// ability's controller with its source as "this": "permanents
        /// your opponents control") are kept from triggering; `None`: every
        /// ability.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        sources: Option<ObjectFilter>,
    },
    /// "[Filter creatures] dying don't cause abilities to trigger" (rules
    /// 700.4, 603.6c, 101.1: the effect overrides the check of a creature
    /// going from the battlefield to a graveyard against every trigger
    /// condition, 603.2). The creature is judged as it last existed on the
    /// battlefield. Leaves-the-battlefield abilities look back in time
    /// (603.10a), so this ability stops them if its source was on the
    /// battlefield before the event (it dies at the same time, itself
    /// included); an ability that triggers on a card being put into a
    /// graveyard "from anywhere" doesn't look back, so only a source still
    /// on the battlefield stops it, and never the dying card's own (the
    /// Hushbringer rulings). Replacement effects still apply (603.6d).
    /// Build it with `StaticAbility::dying_doesnt_trigger(..)`.
    DyingDoesntTrigger { filter: ObjectFilter },
    /// "Ward abilities of [filter permanents] don't trigger" (rules 702.21a,
    /// 101.1: the effect overrides the trigger check, 603.2, of those
    /// permanents' ward abilities, `TriggeredAbility::ward`).
    WardDoesntTrigger { filter: ObjectFilter },
    /// "Coins [who] flip come up heads and [they] win those flips" (rule
    /// 705.3: the stated results are used, not the actual ones). "The first
    /// time you flip one or more coins each turn" is this under the
    /// condition that you haven't flipped coins this turn
    /// (`EventFilter::flipped_coins`), judged as the coins are flipped.
    CoinsComeUpHeads { who: Who },
    /// "If [who] would flip a coin, instead [they] flip two coins and
    /// ignore one" (rules 614.1a, 705): each coin of several is flipped
    /// twice, all the flips seen before choosing; where the two differ, its
    /// flipper chooses which one counts.
    CoinsFlippedTwice { who: Who },
    /// "Each [filter] spell that would cost less than N mana to cast costs N
    /// mana to cast" (rule 601.2f): applied after every increase and
    /// reduction; the mana added is generic. Judged for this ability's
    /// controller with its source as "this", whoever casts the spell.
    MinimumTotalMana { spells: ObjectFilter, mana: u32 },
    /// "You may activate equip abilities any time you could cast an instant"
    /// (rules 702.6a, 602.5d).
    EquipAtInstantSpeed,
    /// "Any time you could mulligan and this card is in your hand, you may
    /// exile all the cards from your hand, then draw that many cards" (rule
    /// 103.5b): answered to `Decision::Mulligan` with this card
    /// (`GameAction::ChooseObjects`), after which its player decides again.
    MayExileHandWhenDecidingToMulligan,
    /// "[Who] skip each combat phase" (rule 500.11): the whole phase, an
    /// additional one included.
    SkipCombatPhases { who: Who },
    /// Space sculptor (rule 702.158a; `mechanics::sector`).
    SpaceSculptor,
    /// "If [who] would roll one or more dice, instead roll that many dice
    /// plus one and ignore [the lowest roll / one you choose]" (rules
    /// 614.1a, 706.6; `mechanics::dice`). With `next_time`, "the next time
    /// [who] would roll one or more dice this turn", on an ability a player
    /// has until end of turn (`Effect::player_gets`), which ends then
    /// (611.2a).
    #[serde(alias = "RollExtraDieIgnoringLowest")]
    RollExtraDie {
        who: Who,
        #[serde(default)]
        ignoring: crate::mechanics::dice::IgnoredRoll,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        next_time: bool,
    },
    /// Rules 706.2, 706.2a: what "you" may do to the result of a die once
    /// you've rolled it: "if you would roll one or more six-sided dice,
    /// instead roll them and you may exchange one result with [...]", or
    /// "after you roll a die, you may [cost]. If you do, increase or
    /// decrease the result by 1" (`mechanics::dice`).
    ChangesRolls {
        /// Only of dice with this many sides.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        sides: Option<u32>,
        change: crate::mechanics::dice::RollChange,
        /// Paid for each change, with nothing to name for it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        cost: Option<Cost>,
        /// "Do this only once each turn" (rule 603.2h).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        once_each_turn: bool,
    },
    /// "[Player] can't venture into the dungeon more than once each turn"
    /// (rules 701.49, 101.2): a player's static (given with `ForPlayers`).
    CantVentureMoreThanOnceEachTurn,
    /// "Damage isn't removed from [filter permanents] during cleanup
    /// steps" (an exception to rule 514.2's removal of all marked damage).
    DamageNotRemovedDuringCleanup { filter: ObjectFilter },
    /// "Untap [filter permanents] during each other player's untap step"
    /// (rule 502.3: the untap step's untapping, extended by the effect to
    /// these permanents of a player who isn't the active player).
    UntapDuringOtherPlayersUntapSteps { filter: ObjectFilter },
    /// "During your next untap step, as you untap your permanents, return
    /// [these] to [their] owner's hand" (rule 502.3), as an effect's rule
    /// (`Effect::rule_about`) through that step
    /// (`ForAsLongAs::ThroughNextUntapStep`): they're returned as part of
    /// that turn-based action, tapped or not, whether or not they'd untap.
    ReturnsToHandAsYouUntap { what: ObjectFilter },
    /// "You may discard this card any time you could cast an instant" (rule
    /// 116.2e): a special action its owner may take with the card in their
    /// hand while they have priority; not an activated ability.
    MayDiscardThis,
    /// "You draw a card during each opponent's draw step" (rule 504.1: the
    /// draw step's turn-based draw, extended to this ability's controller
    /// in each opponent's draw step; not a triggered ability).
    DrawsDuringOpponentsDrawSteps,
    /// "If a triggered ability of [an object matching `sources`] triggers,
    /// that ability triggers an additional time" (rule 603.2d: determine how
    /// many times it triggers, then it triggers that many times; each such
    /// effect adds one). With `cause`, only if an event matching it caused
    /// the ability to trigger ("if a permanent entering the battlefield
    /// causes a triggered ability of a permanent you control to trigger":
    /// `EventFilter::enters(..)`, which also covers the zone change that
    /// put it there; "if a creature dying causes ...":
    /// `EventFilter::dies(..)`). `sources` may name emblems
    /// (`ObjectFilter::emblem()`, rule 114.4). Rule 603.2d: it applies only
    /// to abilities the object has, not to delayed or reflexive triggered
    /// abilities they create. Rule 603.10a: an object leaving the
    /// battlefield looks back, so its own such ability applies to its own
    /// leaves-the-battlefield abilities.
    TriggersAdditionalTime {
        sources: ObjectFilter,
        /// Saved states before this field wrote `"entering": true` for
        /// "a permanent entering the battlefield causes".
        #[serde(
            default,
            alias = "entering",
            deserialize_with = "cause_or_entering",
            skip_serializing_if = "Option::is_none"
        )]
        cause: Option<EventFilter>,
    },
    /// "[This] has all activated [and triggered] abilities of [objects
    /// matching `from`]" (rule 613.1f: an ability-adding effect, layer 6),
    /// the filter judged for this object's controller with it as "this"
    /// ("Elf cards in your graveyard", "the last chosen card"). Rule 607.5:
    /// linked abilities gained together are linked on this object. A
    /// keyword that is an activated ability (equip, cycling, craft, ...:
    /// `mechanics::activated_form`) is an activated ability too (602.1).
    /// With `once_each_turn`, "you may activate each of those abilities
    /// only once each turn" (602.5b): each is gained with that restriction.
    /// With `to`, the objects matching it have them instead ("creatures you
    /// control with +1/+1 counters on them have all activated abilities of
    /// all creature cards exiled with [this]"), both filters judged for
    /// this object's controller with this object as "this"; a gained
    /// ability's "this creature" is the object that has it (113.6, 607.1).
    /// Built with `StaticAbility::has_abilities_of`, then
    /// `.activated_only_once_each_turn()` / `.given_to(..)`. With
    /// `protection` (and not `activated`), "[has] each protection ability
    /// of [them]" (rules 613.1f, 702.16: "as long as a card exiled with
    /// [this] has protection, equipped creature has [it]"):
    /// `StaticAbility::has_protection_abilities_of`. With `loyalty_only`,
    /// "has all loyalty abilities of [them]" (rules 613.1f, 606.2):
    /// `StaticAbility::has_loyalty_abilities_of`; one it already has isn't
    /// gained again (606.3: a permanent's loyalty abilities share one
    /// activation each turn, so a duplicate changes nothing), which also
    /// keeps two such objects from feeding each other copies (613.8b).
    HasAbilitiesOf {
        from: ObjectFilter,
        #[serde(default = "yes", skip_serializing_if = "is_yes")]
        activated: bool,
        #[serde(default)]
        triggered: bool,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        protection: bool,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        once_each_turn: bool,
        /// With `keywords`: "and landwalk" (rule 702.14c: every landwalk
        /// ability of theirs, of any land type).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        landwalk: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        to: Option<ObjectFilter>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        loyalty_only: bool,
        /// "[Has] each [keyword] ability of [them]" (rules 613.1f, 702.1:
        /// "if a creature card with flying was exiled with [this], it has
        /// flying"): their abilities that are one of these keywords, a
        /// variant included (702.11d: hexproof from [quality] is a hexproof
        /// ability). `StaticAbility::has_keyword_abilities_of`.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        keywords: Vec<Keyword>,
        /// "Except for loyalty abilities" (rule 606.2).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        except_loyalty: bool,
        /// "Except mana abilities" (rule 605.1a).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        except_mana: bool,
        /// "You may spend mana as though it were mana of any color to
        /// activate those abilities" (rule 609.4b): each is gained with
        /// `ActivatedAbility::any_color_mana`.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        any_color_mana: bool,
    },
    /// "[This]'s base power [and toughness] is equal to [amount]" (rule
    /// 613.4b: an effect setting power and/or toughness, layer 7b), for the
    /// object that has it, computed as the layers apply. Rule 604.3a: not a
    /// characteristic-defining ability (it's gained, or sets only one).
    SetsBasePowerToughness {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        power: Option<Amount>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        toughness: Option<Amount>,
    },
    /// "You may pay [cost] rather than pay the [keyword] cost of [the
    /// first] [keyword] ability you activate [each turn]" (rule 118.9: an
    /// alternative cost, chosen with `AlternativeCost::Allowed`): equip
    /// (702.6a), power-up (702.193a) or cycling ("you may pay {0} rather
    /// than pay cycling costs", 702.29a: the discard isn't part of the
    /// cycling cost). Write it with
    /// `StaticAbility::alternative_activation_cost`; `first_each_turn`
    /// (`.first_each_turn()`): "of the first equip ability you activate each
    /// turn", "of the first card you cycle each turn". Saved before it
    /// covered cycling, it was `EquipAlternativeCost`.
    #[serde(alias = "EquipAlternativeCost")]
    AlternativeActivationCost {
        #[serde(default = "KeywordAbility::equip")]
        keyword: KeywordAbility,
        cost: ManaCost,
        first_each_turn: bool,
    },
    /// "[Once each turn,] you may pay [cost] rather than pay the mana cost
    /// for [spells] you cast" (rule 118.9: an alternative cost, chosen with
    /// `AlternativeCost::Allowed`, 601.2b; 118.9a: the spell's only one).
    /// `spells` is matched against the card being cast, in the zone it's
    /// cast from ("from exile": `ObjectFilter::card_in_exile()`), with this
    /// ability's controller, its only caster, as "you"; with
    /// `once_each_turn`, this permanent allows it for one spell each turn.
    SpellAlternativeCost {
        spells: ObjectFilter,
        cost: ManaCost,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        once_each_turn: bool,
        /// Whose spells it's for: "a spell, its controller may ..." is
        /// `Who::Any`.
        #[serde(default = "Who::you", skip_serializing_if = "Who::is_you")]
        casters: Who,
        /// What an {X} in `cost` is ("pay {X} ..., where X is that spell's
        /// mana value"): computed with the spell as the object it applies to
        /// (`Quantity::ManaValueOf(Objects::This)` is the spell's).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        x_is: Option<Amount>,
        /// The parts of the alternative cost that aren't mana (rule 118.9:
        /// "you may collect evidence 10 rather than pay the mana cost",
        /// `cost` then being {0}), named in the payment like additional
        /// costs and paid only with it. "This" in them is the spell
        /// ("discard a card that shares a color with that spell").
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        other: Vec<Cost>,
        /// "If you cast a spell this way, you may cast it as though it had
        /// flash" (rule 601.3c): only when it's cast for this cost.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        as_though_flash: bool,
    },
    /// "Equip abilities you activate [that target (filter)] cost {N} less
    /// to activate" (rules 702.6a, 602.2b / 601.2f / 118.7a: a reduction
    /// of the generic mana in the equip ability's cost, never below {0}),
    /// judged once the target is chosen: `targeting` is matched against
    /// the equip ability's target with this ability's controller as "you"
    /// and its source as "this" ("that target this creature"), and
    /// `equipment` against the Equipment whose equip ability it is, the
    /// same way ("this Equipment's equip abilities").
    EquipCostReduction {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        targeting: Option<ObjectFilter>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        equipment: Option<ObjectFilter>,
        amount: u32,
    },
}

/// A static ability, or one saved in an older shape: the unit
/// `"MayBeginGameOnBattlefield"` from before it had terms.
pub(super) fn static_or_saved<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<StaticAbility, D::Error> {
    #[derive(Deserialize)]
    enum Unit {
        MayBeginGameOnBattlefield,
    }
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Saved {
        Unit(Unit),
        Now(Box<StaticAbility>),
    }
    Ok(match Saved::deserialize(d)? {
        Saved::Unit(Unit::MayBeginGameOnBattlefield) => {
            StaticAbility::may_begin_game_on_battlefield()
        }
        Saved::Now(st) => *st,
    })
}

impl StaticAbility {
    /// "You may play [filter cards]" (rules 601.3, 305.1): lands and spells
    /// alike, paying their costs, with no condition or extra cost; the
    /// other `MayPlay` options are off.
    pub fn may_play(filter: ObjectFilter) -> StaticAbility {
        StaticAbility::MayPlay {
            filter,
            cast_only: false,
            free: false,
            once_per_type: false,
            condition: None,
            additional_costs: vec![],
            life_for_mana_value: false,
            exiled_instead_of_graveyard: false,
        }
    }

    /// "You may play [that card] without paying its mana cost" (rules
    /// 118.9, 305.1): `may_play`, for free.
    pub fn may_play_free(filter: ObjectFilter) -> StaticAbility {
        let mut ability = StaticAbility::may_play(filter);
        if let StaticAbility::MayPlay { free, .. } = &mut ability {
            *free = true;
        }
        ability
    }

    /// "[Spells] [casters] cast may be cast without paying their mana
    /// costs" (rule 118.9).
    pub fn cast_without_paying_mana_cost(spells: ObjectFilter, casters: Who) -> StaticAbility {
        StaticAbility::CastWithoutPayingManaCost {
            spells,
            casters,
            as_though_flash: false,
        }
    }

    /// "[Casters] may cast [spells] without paying their mana costs and as
    /// though they had flash" (rules 118.9, 601.3c: the flash only for a
    /// spell cast without paying its mana cost).
    pub fn cast_without_paying_mana_cost_as_though_flash(
        spells: ObjectFilter,
        casters: Who,
    ) -> StaticAbility {
        StaticAbility::CastWithoutPayingManaCost {
            spells,
            casters,
            as_though_flash: true,
        }
    }

    /// "[This] has all activated [and triggered] abilities of [from]"
    /// (rule 613.1f, `StaticAbility::HasAbilitiesOf`).
    pub fn has_abilities_of(from: ObjectFilter, triggered: bool) -> StaticAbility {
        StaticAbility::HasAbilitiesOf {
            from,
            activated: true,
            triggered,
            protection: false,
            once_each_turn: false,
            landwalk: false,
            to: None,
            loyalty_only: false,
            keywords: vec![],
            except_loyalty: false,
            except_mana: false,
            any_color_mana: false,
        }
    }

    /// "[This] has all activated abilities of [from] except for loyalty
    /// abilities. You may spend mana as though it were mana of any color to
    /// activate those abilities" (rules 613.1f, 606.2, 609.4b).
    pub fn has_nonloyalty_abilities_of_with_any_color(from: ObjectFilter) -> StaticAbility {
        let mut this = Self::has_abilities_of(from, false);
        if let StaticAbility::HasAbilitiesOf {
            except_loyalty,
            any_color_mana,
            ..
        } = &mut this
        {
            *except_loyalty = true;
            *any_color_mana = true;
        }
        this
    }

    /// "[This] has all loyalty abilities of [from]" (rules 613.1f, 606.2).
    pub fn has_loyalty_abilities_of(from: ObjectFilter) -> StaticAbility {
        StaticAbility::HasAbilitiesOf {
            from,
            activated: true,
            triggered: false,
            protection: false,
            once_each_turn: false,
            landwalk: false,
            to: None,
            loyalty_only: true,
            keywords: vec![],
            except_loyalty: false,
            except_mana: false,
            any_color_mana: false,
        }
    }

    /// "[This] has each protection ability of [from]" (rules 613.1f,
    /// 702.16).
    pub fn has_protection_abilities_of(from: ObjectFilter) -> StaticAbility {
        StaticAbility::HasAbilitiesOf {
            from,
            activated: false,
            triggered: false,
            protection: true,
            once_each_turn: false,
            landwalk: false,
            to: None,
            loyalty_only: false,
            keywords: vec![],
            except_loyalty: false,
            except_mana: false,
            any_color_mana: false,
        }
    }

    /// "The same is true for ... landwalk [and] protection" of a
    /// `has_keyword_abilities_of` (rules 702.1c, 702.14c, 702.16a: every
    /// ability of either kind).
    pub fn and_landwalk_and_protection(mut self) -> StaticAbility {
        if let StaticAbility::HasAbilitiesOf {
            landwalk,
            protection,
            ..
        } = &mut self
        {
            *landwalk = true;
            *protection = true;
        }
        self
    }
    /// "[This] has each [keyword] ability of [from]", variants included
    /// (rules 613.1f, 702.1, 702.11d).
    pub fn has_keyword_abilities_of(from: ObjectFilter, keywords: &[Keyword]) -> StaticAbility {
        StaticAbility::HasAbilitiesOf {
            from,
            activated: false,
            triggered: false,
            protection: false,
            once_each_turn: false,
            landwalk: false,
            to: None,
            loyalty_only: false,
            keywords: keywords.to_vec(),
            except_loyalty: false,
            except_mana: false,
            any_color_mana: false,
        }
    }

    /// "[This] has all activated abilities of [from] except mana abilities"
    /// (rules 613.1f, 605.1a).
    pub fn has_nonmana_abilities_of(from: ObjectFilter) -> StaticAbility {
        let mut this = Self::has_abilities_of(from, false);
        if let StaticAbility::HasAbilitiesOf { except_mana, .. } = &mut this {
            *except_mana = true;
        }
        this
    }

    /// "Mana of any type can be spent to activate [filter]'s abilities"
    /// (rule 609.4b).
    pub fn any_type_of_mana_for_abilities_of(filter: ObjectFilter) -> StaticAbility {
        StaticAbility::SpendAsThoughAnyColor {
            mana: None,
            abilities_of: filter,
            any_type: true,
        }
    }

    /// "You may activate each of those abilities only once each turn"
    /// (rule 602.5b) on a `HasAbilitiesOf`.
    pub fn activated_only_once_each_turn(self) -> StaticAbility {
        let mut this = self;
        if let StaticAbility::HasAbilitiesOf { once_each_turn, .. } = &mut this {
            *once_each_turn = true;
        }
        this
    }
}

impl StaticAbility {
    /// "Players can't pay life [or sacrifice `sacrifice`] to cast spells or
    /// activate abilities [that aren't mana abilities]" (rules 101.2, 118.3,
    /// 119.4b; see `PlayersCantPayForCosts`).
    pub fn players_cant_pay_for_costs(
        life: bool,
        sacrifice: Option<ObjectFilter>,
        mana_abilities: bool,
    ) -> StaticAbility {
        StaticAbility::PlayersCantPayForCosts {
            life,
            sacrifice,
            mana_abilities,
        }
    }

    /// "You may spend [mana / `mana` mana] as though it were mana of [any
    /// color / `as_color`]" (rule 609.4b), for every cost; narrow it to
    /// some spells with `for_spells`.
    pub fn spend_mana_as_though(
        mana: Option<crate::mana::Color>,
        as_color: Option<crate::mana::Color>,
    ) -> StaticAbility {
        StaticAbility::SpendManaAsThough {
            mana,
            as_color,
            spells: None,
            snow_only: false,
        }
    }

    /// "Mana from snow sources" for a `SpendManaAsThough` (rules 609.4b,
    /// 106.3); other statics unchanged.
    pub fn from_snow_sources(mut self) -> StaticAbility {
        if let StaticAbility::SpendManaAsThough { snow_only, .. } = &mut self {
            *snow_only = true;
        }
        self
    }

    /// "... to cast [filter] spells" (rule 609.4b): a `SpendManaAsThough`
    /// that applies only to casting matching spells.
    pub fn for_spells(mut self, filter: ObjectFilter) -> StaticAbility {
        if let StaticAbility::SpendManaAsThough { spells, .. } = &mut self {
            *spells = Some(filter);
        }
        self
    }

    /// "[Filter permanents] entering the battlefield don't cause abilities
    /// to trigger" (rules 603.6a, 101.1); narrowed to the abilities of some
    /// permanents with `.of_sources(..)`.
    pub fn entering_doesnt_trigger(filter: ObjectFilter) -> StaticAbility {
        StaticAbility::EnteringDoesntTrigger {
            filter,
            sources: None,
        }
    }

    /// "Damage can't be prevented" (rule 615.12).
    pub fn damage_cant_be_prevented() -> StaticAbility {
        StaticAbility::DamageCantBePrevented {
            from: None,
            to: None,
            combat_only: false,
            or_redirected: false,
        }
    }

    /// "Combat damage can't be prevented" (rule 615.12).
    pub fn combat_damage_cant_be_prevented() -> StaticAbility {
        StaticAbility::DamageCantBePrevented {
            from: None,
            to: None,
            combat_only: true,
            or_redirected: false,
        }
    }

    /// "Combat damage that would be dealt by [filter sources] can't be
    /// prevented" (rules 615.12, 120.2a).
    pub fn combat_damage_from_cant_be_prevented(from: ObjectFilter) -> StaticAbility {
        StaticAbility::DamageCantBePrevented {
            from: Some(from),
            to: None,
            combat_only: true,
            or_redirected: false,
        }
    }

    /// "Damage that would be dealt by [filter sources] can't be prevented"
    /// (rule 615.12): all their damage, combat and noncombat (120.2).
    pub fn damage_from_cant_be_prevented(from: ObjectFilter) -> StaticAbility {
        StaticAbility::DamageCantBePrevented {
            from: Some(from),
            to: None,
            combat_only: false,
            or_redirected: false,
        }
    }

    /// "[Filter creatures] dying don't cause abilities to trigger" (rules
    /// 700.4, 603.6c, 603.10a, 101.1; `StaticAbility::DyingDoesntTrigger`).
    pub fn dying_doesnt_trigger(filter: ObjectFilter) -> StaticAbility {
        StaticAbility::DyingDoesntTrigger { filter }
    }

    /// "... don't cause abilities of [sources] to trigger" (rule 603.6a):
    /// an `EnteringDoesntTrigger` that keeps only these permanents'
    /// abilities from triggering. Other statics are unchanged.
    pub fn of_sources(self, sources: ObjectFilter) -> StaticAbility {
        match self {
            StaticAbility::EnteringDoesntTrigger { filter, .. } => {
                StaticAbility::EnteringDoesntTrigger {
                    filter,
                    sources: Some(sources),
                }
            }
            other => other,
        }
    }

    /// "You have [ability]" (`StaticAbility::YouHave`): "you have shroud"
    /// is `StaticAbility::you_have(Ability::Keyword(Keyword::Shroud))`.
    pub fn you_have(ability: Ability) -> StaticAbility {
        StaticAbility::YouHave(Box::new(ability))
    }

    /// "[`to`] have all activated abilities of ..." (rule 613.1f), for a
    /// `HasAbilitiesOf`: the objects matching `to` have them, not this.
    pub fn given_to(mut self, filter: ObjectFilter) -> StaticAbility {
        if let StaticAbility::HasAbilitiesOf { to, .. } = &mut self {
            *to = Some(filter);
        }
        self
    }

    /// "Activated abilities of [sources] cost {N} less to activate" (rules
    /// 602.2b / 601.2f / 118.7a).
    pub fn activation_cost_reduction(sources: ObjectFilter, amount: Amount) -> StaticAbility {
        StaticAbility::ActivationCostReduction {
            sources,
            amount,
            targeting: None,
            min_mana: 0,
            abilities: WhichAbilities::Included,
            activators: None,
        }
    }

    /// "This effect can't reduce the mana in that cost to less than [n]
    /// mana" (rules 601.2f, 118.7a), for an `ActivationCostReduction`.
    pub fn leaving_at_least(mut self, n: u32) -> StaticAbility {
        if let StaticAbility::ActivationCostReduction { min_mana, .. } = &mut self {
            *min_mana = n;
        }
        self
    }

    /// "Activated abilities of [sources] that target [targeting] cost {N}
    /// less to activate" (rules 602.2b / 601.2f / 118.7a), judged with the
    /// chosen targets.
    pub fn activation_cost_reduction_targeting(
        sources: ObjectFilter,
        targeting: ObjectFilter,
        amount: Amount,
    ) -> StaticAbility {
        StaticAbility::ActivationCostReduction {
            sources,
            amount,
            targeting: Some(targeting),
            min_mana: 0,
            abilities: WhichAbilities::Included,
            activators: None,
        }
    }

    /// "[Spells] you cast cost [mana symbols] less to cast" (rules
    /// 118.7b-d): `mana` as printed ("{W}{U}{B}{R}{G}").
    pub fn cost_reduction_mana(spells: ObjectFilter, mana: &str) -> StaticAbility {
        StaticAbility::CostReductionMana {
            spells,
            mana: ManaCost::parse(mana).expect("bad mana cost"),
            per: None,
            colored_only: false,
        }
    }

    /// "This effect reduces only the amount of colored mana you pay", on a
    /// `cost_reduction_mana` (an exception to rule 118.7c).
    pub fn reducing_only_colored_mana(self) -> StaticAbility {
        match self {
            StaticAbility::CostReductionMana {
                spells, mana, per, ..
            } => StaticAbility::CostReductionMana {
                spells,
                mana,
                per,
                colored_only: true,
            },
            other => panic!("reducing_only_colored_mana on {other:?}"),
        }
    }

    /// "... cost [mana symbols] less to cast for each [object matching
    /// `per`]" (rules 118.7b-d): the reduction once per such object.
    pub fn cost_reduction_mana_per(
        spells: ObjectFilter,
        mana: &str,
        per: ObjectFilter,
    ) -> StaticAbility {
        StaticAbility::CostReductionMana {
            spells,
            mana: ManaCost::parse(mana).expect("bad mana cost"),
            per: Some(per),
            colored_only: false,
        }
    }

    /// Rule 603.2d: "if a triggered ability of [sources] triggers, that
    /// ability triggers an additional time".
    pub fn triggers_additional_time(sources: ObjectFilter) -> StaticAbility {
        StaticAbility::TriggersAdditionalTime {
            sources,
            cause: None,
        }
    }

    /// Rule 603.2d: "if [cause] causes a triggered ability of [sources] to
    /// trigger, that ability triggers an additional time" ("a permanent
    /// entering the battlefield": `EventFilter::enters(..)`; "a creature
    /// dying": `EventFilter::dies(..)`).
    pub fn triggers_additional_time_caused_by(
        sources: ObjectFilter,
        cause: EventFilter,
    ) -> StaticAbility {
        StaticAbility::TriggersAdditionalTime {
            sources,
            cause: Some(cause),
        }
    }
}

/// A question about one static ability: whether it's one that's looked for.
/// (Not a type parameter where the body is long: it's asked in some hundred
/// places, and each would be compiled again.)
pub(crate) type AsksStatic<'a> = &'a dyn Fn(&StaticAbility) -> bool;
