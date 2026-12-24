//! Builders shared by the cards of Odyssey, Torment and Judgment.

use mtg_engine_core::ability::{
    Ability, ActivatedAbility, Cost, Keyword, PreventionAmount, Restriction, StaticAbility, Who,
};
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, CharacteristicChanges, Condition, DamageShield, DamageTo,
    Effect, LibraryPosition, ManaProduce, Objects, PlayerRef, ResolutionCost, RestDestination,
};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

use crate::{all_colors, count, mana, mana_ability, threshold, you_control_one};

/// "Threshold — As long as there are seven or more cards in your graveyard,
/// this creature gets +P/+T" (the ability word, rule 207.2c).
pub fn threshold_pump(power: i32, toughness: i32) -> Ability {
    Ability::as_long_as(
        threshold(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(power),
            toughness: Amount::Fixed(toughness),
        },
    )
}

/// "Threshold — As long as there are seven or more cards in your graveyard,
/// this [permanent] has [ability]".
pub fn threshold_has(ability: Ability) -> Ability {
    Ability::as_long_as(
        threshold(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(ability),
        },
    )
}

/// "Threshold — ... this creature has [keyword]".
pub fn threshold_keyword(keyword: Keyword) -> Ability {
    threshold_has(Ability::Keyword(keyword))
}

/// "Threshold — ... this creature is [color] and has [abilities]".
pub fn threshold_becomes(color: Color, abilities: Vec<Ability>) -> Ability {
    Ability::as_long_as(
        threshold(),
        StaticAbility::SetCharacteristics {
            filter: ObjectFilter::attached_self(),
            changes: CharacteristicChanges {
                set_colors: Some(vec![color]),
                add_abilities: abilities,
                ..Default::default()
            },
        },
    )
}

/// "Threshold — [Costs]: [Effect]. Activate only if there are seven or more
/// cards in your graveyard." (rule 602.5b).
pub fn threshold_activated(costs: Vec<Cost>, targets: Vec<TargetSpec>, effect: Effect) -> Ability {
    Ability::Activated(ActivatedAbility {
        condition: Some(threshold()),
        ..ActivatedAbility::new(costs, targets, effect)
    })
}

/// "[Objects] gain protection from the color of your choice until end of
/// turn" (rules 608.2d, 611.2c: the chosen color is fixed into it).
pub fn gains_protection_from_chosen_color(what: Objects) -> Effect {
    Effect::seq(vec![
        Effect::ChooseColor,
        Effect::gain_ability(
            what,
            Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).chosen_color()),
        ),
    ])
}

/// What a permanent is once it "becomes [a basic land type]" (rule 305.7: it
/// loses its other land types).
pub fn land_of_type(land_type: &str) -> ContinuousEffectKind {
    ContinuousEffectKind::Characteristics(CharacteristicChanges {
        set_subtypes: Some(vec![land_type.to_string()]),
        ..Default::default()
    })
}

/// "Target land".
pub fn target_land() -> TargetSpec {
    TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Land))
}

/// "Enchanted [permanent] has [ability]".
pub fn attached_has(ability: Ability) -> Ability {
    Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(ability),
    })
}

/// "The number of cards named [name] in all graveyards".
pub fn named_in_graveyards(name: &str) -> Amount {
    count(ObjectFilter::card_in_graveyard().named(name))
}

/// "The number of cards in all graveyards with the same name as that spell",
/// the one the ability triggered on.
pub fn same_named_in_graveyards() -> Amount {
    count(ObjectFilter::card_in_graveyard().same_name_as(Objects::Triggering))
}

/// "This creature's power and toughness are each equal to [number]" (rule
/// 604.3: a characteristic-defining ability).
pub fn power_and_toughness_are(amount: Amount) -> Ability {
    Ability::Static(StaticAbility::CharacteristicPowerToughness {
        power: amount.clone(),
        toughness: amount,
    })
}

/// "Target player draws N cards, then discards M cards."
pub fn player_draws_then_discards(player: PlayerRef, draws: i32, discards: i32) -> Effect {
    Effect::seq(vec![
        Effect::DrawCards {
            player,
            count: Amount::Fixed(draws),
        },
        Effect::Discard {
            player,
            count: Some(Amount::Fixed(discards)),
        },
    ])
}

/// "This creature enters with N +1/+1 counters on it."
pub fn enters_with_plus_one_counters(n: Amount) -> Ability {
    Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: n,
        condition: None,
    })
}

/// The Phantoms' "If damage would be dealt to this creature, prevent that
/// damage. Remove a +1/+1 counter from this creature." (rules 615.1a, 615.5).
pub fn phantom_prevention() -> Ability {
    Ability::Static(StaticAbility::Prevent {
        combat: None,
        to: Some(ObjectFilter::attached_self()),
        to_player: None,
        from: None,
        amount: PreventionAmount::All,
        then: Some(Box::new(Effect::RemoveCounters {
            from: Objects::This,
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
        })),
    })
}

/// "[Effect] unless [player] pays [cost]" (rule 118.12a).
pub fn unless_paid(payer: PlayerRef, cost: ResolutionCost, effect: Effect) -> Effect {
    Effect::PayOrElse {
        payer,
        cost,
        then: None,
        otherwise: Some(Box::new(effect)),
    }
}

/// A `ResolutionCost` of mana alone.
pub fn mana_to_pay(cost: &str) -> ResolutionCost {
    ResolutionCost::Mana {
        mana: crate::cost(cost),
        life: 0,
    }
}

/// "The next time a [filter] source of your choice would deal damage this
/// turn, prevent that damage", to anything (rules 609.7, 615.8).
pub fn shield_against_chosen_source(sources: ObjectFilter) -> Effect {
    DamageShield::dealt_by(Objects::This)
        .next_time()
        .from_chosen_source(sources)
}

/// "If a [color] source would deal damage to you, prevent 2 of that damage."
pub fn sphere(color: Color) -> Ability {
    Ability::Static(StaticAbility::Prevent {
        combat: None,
        to: None,
        to_player: Some(Who::You),
        from: Some(ObjectFilter::in_zone(FilterZone::Any).color(color)),
        amount: PreventionAmount::N(Amount::Fixed(2)),
        then: None,
    })
}

/// Each player chooses as many of their `filter` objects as the player with
/// the fewest has.
pub fn keep_the_fewest(filter: ObjectFilter) -> Effect {
    let yours = count(filter.clone().you_control());
    let theirs = count(filter.clone().opponent_controls());
    // Rules 101.4, 608.2e: each player in turn order, the active player
    // first, knowing what was chosen before.
    Effect::ForEachPlayer {
        players: PlayerRef::EachPlayer,
        effect: Box::new(Effect::ChooseObjects {
            chooser: PlayerRef::ThatPlayer,
            filter: filter.controlled_by_that_player(),
            count: Amount::Min(vec![yours, theirs]),
            add_to_chosen: true,
            per_type: false,
            up_to: false,
            together: vec![],
        }),
    }
}

/// "Each player chooses a number of lands they control equal to the number
/// of lands controlled by the player who controls the fewest, then
/// sacrifices the rest. Players discard cards and sacrifice creatures the
/// same way."
pub fn balance() -> Effect {
    let sacrifice_the_rest = |all: ObjectFilter, kept: &'static str| {
        Effect::sacrifice_by(
            Objects::Matching(all.other_than(Objects::named(kept))),
            PlayerRef::EachPlayer,
        )
    };
    let lands = || ObjectFilter::permanent().with_type(CardType::Land);
    Effect::seq(vec![
        keep_the_fewest(lands()).named("lands kept"),
        sacrifice_the_rest(lands(), "lands kept"),
        keep_the_fewest(ObjectFilter::card_in_hand()).named("cards kept"),
        Effect::DiscardObjects(Objects::Matching(
            ObjectFilter::card_in_hand().other_than(Objects::named("cards kept")),
        )),
        keep_the_fewest(ObjectFilter::creature()).named("creatures kept"),
        sacrifice_the_rest(ObjectFilter::creature(), "creatures kept"),
    ])
}

/// "[Player] exiles N cards from their graveyard" (all of them if they have
/// fewer).
pub fn exile_from_graveyard(player: PlayerRef, n: u32) -> Effect {
    Effect::ChooseCards {
        chooser: player,
        from: CardSource::GraveyardOf(player),
        filter: ObjectFilter::card_in_graveyard(),
        min: n,
        max: n,
        destination: CardDestination::Exile,
        rest: RestDestination::Stay,
        together: vec![],
    }
}

/// "Unless [player] exiles N cards from their graveyard", as a payment (rule
/// 118.3: only a player who has that many can). `theirs` is that player's
/// cards.
pub fn exiling_cards(player: PlayerRef, theirs: ObjectFilter, n: u32) -> ResolutionCost {
    ResolutionCost::Perform {
        effect: Box::new(exile_from_graveyard(player, n)),
        payable: Some(Condition::AmountAtLeast {
            amount: count(theirs),
            n: n as i32,
        }),
    }
}

/// "Unless you put N cards from your graveyard on the bottom of your
/// library", as a payment (rules 118.3, 401.4: in the order you choose).
pub fn putting_cards_on_the_bottom(n: u32) -> ResolutionCost {
    let yours = ObjectFilter::card_in_graveyard().you_own();
    ResolutionCost::Perform {
        effect: Box::new(Effect::seq(vec![
            Effect::choose_objects(PlayerRef::Controller, yours.clone(), n).named("bottomed"),
            Effect::PutIntoLibrary {
                what: Objects::named("bottomed"),
                position: LibraryPosition::BottomArrangedByOwner,
            },
        ])),
        payable: Some(Condition::AmountAtLeast {
            amount: count(yours),
            n: n as i32,
        }),
    }
}

/// "Return the exiled cards to the battlefield under their owners' control"
/// (rule 607.2a: those this exiled).
pub fn return_exiled_cards() -> Effect {
    Effect::PutOntoBattlefield {
        what: Objects::ExiledWithThis,
        owner_controls: true,
        tapped: false,
        counters: vec![],
        under: None,
        attached_to: None,
    }
}

/// "Exile a land you control", for the ability that returns it.
pub fn exile_a_land_with_this() -> Effect {
    Effect::seq(vec![
        Effect::choose_objects(
            PlayerRef::Controller,
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
            1,
        )
        .named("chosen"),
        Effect::ExileWithSource(Objects::named("chosen")),
    ])
}

/// "Return [the] target cards from an opponent's graveyard to their hand",
/// all at once, for an ability with another target after them.
pub fn return_opponents_targeted_cards() -> Effect {
    Effect::ReturnToHand(Objects::Matching(
        ObjectFilter::card_in_graveyard()
            .opponent_controls()
            .among_targets(),
    ))
}

/// "{2}{B}, {T}: Destroy target [color] creature."
pub fn possessed_destroys(color: Color, name: &str) -> Ability {
    Ability::activated(
        vec![mana("{2}{B}"), Cost::Tap],
        vec![TargetSpec::object(ObjectFilter::creature().color(color))],
        Effect::Destroy(Objects::Target(0)),
    )
    .with_text(&format!(
        "{{2}}{{B}}, {{T}}: Destroy target {name} creature."
    ))
}

/// "{T}: Add {A} or {B}. Activate only if you control a Swamp."
pub fn with_a_swamp(options: [ManaType; 2]) -> Ability {
    Ability::Activated(ActivatedAbility {
        mana_ability: true,
        condition: Some(you_control_one(
            ObjectFilter::permanent().you_control().subtype("Swamp"),
        )),
        ..ActivatedAbility::new(
            vec![Cost::Tap],
            vec![],
            Effect::produce(ManaProduce::Choice {
                options: options.to_vec(),
                count: 1,
            }),
        )
    })
}

/// The Incarnations' "As long as this card is in your graveyard and you
/// control a [land], creatures you control have [keyword]" (rule 113.6b: it
/// works from the graveyard, and only there).
pub fn incarnation(land: &str, keyword: Keyword) -> Ability {
    Ability::as_long_as(
        Condition::All(vec![
            Condition::this_card_in_your_graveyard(),
            you_control_one(ObjectFilter::permanent().you_control().subtype(land)),
        ]),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::creature().you_control(),
            ability: Box::new(Ability::Keyword(keyword)),
        },
    )
}

/// "Any player may have this deal N damage to them. If no one does,
/// [effect]" (rule 101.4: each player in turn order is asked, also once
/// another has taken it, as Dash Hopes's ruling has it).
pub fn unless_any_player_damaged(damage: i32, effect: Effect) -> Effect {
    Effect::AnyPlayerMayPay {
        cost: ResolutionCost::Perform {
            effect: Box::new(Effect::damage(
                damage,
                DamageTo::Players(PlayerRef::ThatPlayer),
            )),
            payable: None,
        },
        then: None,
        otherwise: Some(Box::new(effect)),
    }
}

/// "[Effect] unless [player] has this deal N damage to them" (rule 608.2d:
/// the player chooses as it resolves).
pub fn unless_damaged(player: PlayerRef, damage: i32, effect: Effect) -> Effect {
    Effect::ChosenBy {
        chooser: player,
        effect: Box::new(Effect::ChoiceOf(vec![
            Effect::damage(damage, DamageTo::Players(player)),
            effect,
        ])),
    }
}

/// "This deals N damage to each creature and each player": one instruction,
/// all at once (rule 120.4d).
pub fn damage_each_creature_and_player(creatures: ObjectFilter, n: i32) -> Effect {
    Effect::damage(
        n,
        DamageTo::Several(vec![
            DamageTo::Each(creatures),
            DamageTo::Players(PlayerRef::EachPlayer),
        ]),
    )
}

/// "Threshold — ... this creature can't block."
pub fn threshold_cant_block() -> Ability {
    Ability::as_long_as(
        threshold(),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBlock,
        },
    )
}

/// "{T}: Add {C}. This land deals 1 damage to you."
pub fn painful_mana(color: ManaType) -> Ability {
    mana_ability(
        vec![Cost::Tap],
        Effect::seq(vec![
            Effect::add_mana(color),
            Effect::damage(1, DamageTo::Players(PlayerRef::Controller)),
        ]),
    )
}

/// "{1}, {T}: Add {A}{B}."
pub fn one_and_tap_for(a: ManaType, b: ManaType) -> Ability {
    mana_ability(
        vec![mana("{1}"), Cost::Tap],
        Effect::produce(ManaProduce::Fixed(vec![a, b])),
    )
}

/// "{T}, Sacrifice this [permanent]: Add one mana of any color."
pub fn sacrifice_for_any_color() -> Ability {
    mana_ability(
        vec![Cost::Tap, Cost::SacrificeThis],
        Effect::produce(ManaProduce::Choice {
            options: all_colors(),
            count: 1,
        }),
    )
}
