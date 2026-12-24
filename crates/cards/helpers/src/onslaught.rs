//! Builders for the cards of Onslaught, Legions and Scourge: creature
//! types counted, boosted and chosen, and triggers on being turned face up.

use crate::count;
use mtg_engine_core::ability::{
    Ability, Cost, Instead, Keyword, ProposedEvent, Restriction, StaticAbility, Trigger, Who,
};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Aggregate, Amount, CardDestination, CardSource, CharacteristicChanges, Effect, ForAsLongAs,
    LibraryPosition, Objects, PlayerRef, Quantity, ResolutionCost, RestDestination,
};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{
    ControllerFilter, FilterZone, ObjectFilter, SharedQuality, TargetFilter, TargetSpec,
};

/// "Goblins": every permanent with this subtype (rule 109.2: a creature type
/// alone means a permanent of it, whether or not it's a creature).
pub fn of_type(subtype: &str) -> ObjectFilter {
    ObjectFilter::permanent().subtype(subtype)
}

/// "Goblin creatures": every creature with this subtype.
pub fn creatures_of_type(subtype: &str) -> ObjectFilter {
    ObjectFilter::creature().subtype(subtype)
}

/// "The number of Goblins on the battlefield".
pub fn number_of(subtype: &str) -> Amount {
    count(of_type(subtype))
}

/// "Sacrifice a Goblin" as a cost.
pub fn sacrifice_a(subtype: &str) -> Cost {
    Cost::SacrificeMatching(of_type(subtype))
}

/// "When this creature is turned face up, [effect]" (rule 708.8).
pub fn when_turned_face_up(targets: Vec<TargetSpec>, effect: Effect, text: &str) -> Ability {
    Ability::triggered(Trigger::turned_face_up(), targets, effect).with_text(text)
}

/// "[Filter] can't block / can't be blocked / ..." as a static ability.
pub fn restricted(filter: ObjectFilter, restriction: Restriction) -> Ability {
    Ability::Static(StaticAbility::Restriction {
        filter,
        restriction,
    })
}

/// "[These] become the creature type of your choice until end of turn"
/// (rules 205.1a, 205.3m: it replaces their creature types).
pub fn become_type_of_choice(what: Objects) -> Effect {
    Effect::seq(vec![
        Effect::ChooseCreatureType,
        become_the_chosen_type(what),
    ])
}

/// "[These] get +`power`/+`toughness` until end of turn" for amounts.
pub fn pump_by(what: impl Into<Objects>, power: Amount, toughness: Amount) -> Effect {
    Effect::Pump {
        what: what.into(),
        power,
        toughness,
    }
}

/// "You may [effect]" (rule 608.2d).
pub fn may(effect: Effect) -> Effect {
    Effect::Optional {
        effect: Box::new(effect),
    }
}

/// "You may search your library for a [filter] card, reveal it, put it into
/// your hand, then shuffle" (rule 701.23b).
pub fn may_search_to_hand(filter: ObjectFilter) -> Effect {
    may(Effect::search_library(filter, 1, CardDestination::Hand))
}

/// "A [subtype] card" to search a library for.
pub fn library_card(subtype: &str) -> ObjectFilter {
    ObjectFilter::card_in_library().subtype(subtype)
}

/// "Return [these cards] to the battlefield" under their owners' control.
pub fn return_under_owners_control(what: Objects) -> Effect {
    Effect::PutOntoBattlefield {
        what,
        owner_controls: true,
        tapped: false,
        counters: vec![],
        under: None,
        attached_to: None,
    }
}

/// "[Player] sacrifices `n` [filter]" (rule 701.21a), of their choice.
pub fn sacrifices(player: PlayerRef, filter: ObjectFilter, n: i32) -> Effect {
    Effect::PlayerSacrifices {
        player,
        filter,
        count: Amount::Fixed(n),
    }
}

/// "You may put a [filter] card from your hand onto the battlefield".
pub fn may_put_from_hand(filter: ObjectFilter) -> Effect {
    Effect::ChooseCards {
        chooser: PlayerRef::Controller,
        from: CardSource::HandOf(PlayerRef::Controller),
        filter,
        min: 0,
        max: 1,
        destination: CardDestination::Battlefield,
        rest: RestDestination::Stay,
        together: vec![],
    }
}

/// Any card or permanent, wherever it is, with this subtype.
pub fn any_of_type(subtype: &str) -> ObjectFilter {
    ObjectFilter::in_zone(FilterZone::Any).subtype(subtype)
}

/// "The greatest mana value among permanents you control".
pub fn greatest_mana_value() -> Amount {
    Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::permanent().you_control()),
        what: Aggregate::GreatestManaValue,
    }
}

/// The Dragon Auras' "When a creature with mana value 6 or greater enters,
/// you may return this card from your graveyard to the battlefield attached
/// to that creature" (rule 113.6k: it works from the graveyard).
pub fn returns_attached_to_a_big_creature() -> Ability {
    Ability::triggered_from_graveyard(
        Trigger::enters(ObjectFilter::creature().min_mana_value(6)),
        None,
        vec![],
        may(Effect::PutOntoBattlefield {
            what: Objects::This,
            owner_controls: false,
            tapped: false,
            counters: vec![],
            under: None,
            attached_to: Some(Objects::Triggering),
        }),
    )
    .with_text("When a creature with mana value 6 or greater enters, you may return this card from your graveyard to the battlefield attached to that creature.")
}

/// A depletion counter (rule 122.1).
pub fn depletion() -> CounterKind {
    CounterKind::Named("depletion".into())
}

/// The number of `counter` counters on this permanent.
pub fn counters_on_this(counter: CounterKind) -> Amount {
    Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(counter),
    }
}

/// "[Player] reveals `count` cards from their hand and you choose one of
/// them. That player discards that card": `hand` is the cards of that
/// player's hand.
pub fn reveals_and_discards(player: PlayerRef, hand: ObjectFilter, count: Amount) -> Effect {
    Effect::seq(vec![
        // Rule 608.2d: the player picks the cards they reveal.
        Effect::ChooseObjects {
            chooser: player,
            filter: hand.clone(),
            count,
            add_to_chosen: false,
            per_type: false,
            up_to: false,
            together: vec![],
        }
        .named("revealed"),
        Effect::Reveal(Objects::named("revealed")),
        Effect::choose_objects(
            PlayerRef::Controller,
            hand.among(Objects::named("revealed")),
            1,
        )
        .named("chosen"),
        Effect::DiscardObjects(Objects::named("chosen")),
    ])
}

/// "You may pay {X}. If you do, [effect]" (rule 107.3f: X is chosen as it's
/// paid).
pub fn may_pay_x(then: Effect) -> Effect {
    Effect::PayOrElse {
        payer: PlayerRef::Controller,
        cost: ResolutionCost::Mana {
            mana: crate::cost("{X}"),
            life: 0,
        },
        then: Some(Box::new(then)),
        otherwise: None,
    }
}

/// "Target opponent or planeswalker" (rule 115.1).
pub fn opponent_or_planeswalker() -> TargetSpec {
    TargetSpec::with_filter(TargetFilter::AnyOf(vec![
        TargetFilter::Player(ControllerFilter::Opponent),
        TargetFilter::Object(ObjectFilter::permanent().with_type(CardType::Planeswalker)),
    ]))
}

/// "Look at the top `count` cards of your library, then put them back in any
/// order" (rules 401.4, 608.2d).
pub fn rearrange_top(count: Amount) -> Effect {
    Effect::PutIntoLibrary {
        what: Objects::TopOfLibrary {
            of: PlayerRef::Controller,
            count: Box::new(count),
        },
        position: LibraryPosition::TopInAnyOrder,
    }
}

/// "Reveal cards from the top of your library until you reveal a nonland
/// card. [`then`]. Put the revealed cards on the bottom of your library in
/// any order", `then` made from that card's mana value (0 if there was
/// none).
pub fn reveal_until_nonland(then: impl FnOnce(Amount) -> Effect) -> Effect {
    Effect::seq(vec![
        Effect::RevealUntil {
            player: PlayerRef::Controller,
            filter: ObjectFilter::card_in_library().not_type(CardType::Land),
            destination: CardDestination::Stay,
            rest: RestDestination::Stay,
            count: None,
            choose: None,
        }
        .named("revealed"),
        then(Amount::Quantity {
            of: Objects::named("revealed"),
            what: Quantity::ManaValue,
        }),
        Effect::PutIntoLibrary {
            what: Objects::named("all revealed"),
            position: LibraryPosition::BottomInAnyOrder,
        },
    ])
}

/// The Words cycle's "The next time you would draw a card this turn,
/// [`effect`] instead" (rules 614.1a, 614.11): used up by the first draw it
/// replaces.
pub fn next_draw_becomes(effect: Effect) -> Effect {
    Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::Draw {
            who: Who::You,
            condition: None,
            already_drawn: 0,
        },
        instead: Instead::NextTimeOnly(Box::new(Instead::Effect(Box::new(effect)))),
    })])
}

/// The Couriers' "You may choose not to untap this creature during your untap
/// step" and "[mana], {T}: Target [subtype] creature gets +2/+2 and has
/// [keyword] for as long as this creature remains tapped."
pub fn courier(
    creature: CardDefinition,
    mana_cost: &str,
    subtype: &str,
    keyword: Keyword,
    text: &str,
) -> CardDefinition {
    creature
        // Rule 502.3.
        .with_ability(Ability::Static(StaticAbility::MayChooseNotToUntap))
        .with_ability(
            Ability::activated(
                vec![crate::mana(mana_cost), Cost::Tap],
                vec![TargetSpec::object(creatures_of_type(subtype))],
                // Rule 611.2b.
                Effect::ForAsLongAs {
                    condition: for_as_long_as_this_is_tapped(),
                    effect: Box::new(Effect::seq(vec![
                        Effect::pump(0, 2, 2),
                        Effect::gain_keyword(Objects::Target(0), keyword),
                    ])),
                },
            )
            .with_text(text),
        )
}

/// "For as long as this [permanent] remains tapped" (rule 611.2b).
pub fn for_as_long_as_this_is_tapped() -> ForAsLongAs {
    ForAsLongAs::Matches {
        what: Objects::This,
        filter: ObjectFilter::permanent().tapped(true),
    }
}

/// "You may search your library for a card named [name], reveal it, put it
/// into your hand, then shuffle" (rule 701.23b).
pub fn may_search_for_named(name: &str) -> Effect {
    may_search_to_hand(ObjectFilter::card_in_library().named(name))
}

/// "[This]'s power and toughness are each equal to [amount]" (rule 604.3).
pub fn power_and_toughness_equal(amount: Amount) -> Ability {
    Ability::Static(StaticAbility::CharacteristicPowerToughness {
        power: amount.clone(),
        toughness: amount,
    })
}

/// "Counter target spell unless its controller pays [cost]" (rule 118.12a).
pub fn counter_unless_pays(cost: ResolutionCost) -> Effect {
    Effect::PayOrElse {
        payer: PlayerRef::ControllerOfTarget(0),
        cost,
        then: None,
        otherwise: Some(Box::new(Effect::counter(0))),
    }
}

/// "You may sacrifice it. If you do, [then]" (rule 118.12), "it" the source.
pub fn may_sacrifice_it(then: Effect) -> Effect {
    Effect::PayOrElse {
        payer: PlayerRef::Controller,
        cost: ResolutionCost::Sacrifice {
            filter: ObjectFilter::attached_self(),
        },
        then: Some(Box::new(then)),
        otherwise: None,
    }
}

/// "[These] become that type until end of turn", the creature type just
/// chosen (rules 205.1a, 205.3m: it replaces their creature types).
pub fn become_the_chosen_type(what: Objects) -> Effect {
    Effect::until_end_of_turn(
        what,
        ContinuousEffectKind::Characteristics(CharacteristicChanges {
            set_chosen_type: true,
            ..Default::default()
        }),
    )
}

/// The Crowns' "Sacrifice this Aura: Enchanted creature and other creatures
/// that share a creature type with it [effect]", `effect` made from those
/// creatures: the creature the sacrificed Aura was attached to (rule 608.2h)
/// and the ones that share a type with it as the ability resolves.
pub fn crown(effect: impl FnOnce(Objects) -> Effect, text: &str) -> Ability {
    let enchanted = || ObjectFilter::permanent().among(Objects::Attached);
    let them = ObjectFilter::creature().any_of(vec![
        enchanted(),
        ObjectFilter::permanent().shares(SharedQuality::CreatureType, enchanted()),
    ]);
    Ability::activated(
        vec![Cost::SacrificeThis],
        vec![],
        effect(Objects::Matching(them)),
    )
    .with_text(text)
}

/// "Gustcloak": "you may untap [it] and remove it from combat" (rule 506.4).
pub fn may_untap_and_leave_combat(what: Objects) -> Effect {
    may(Effect::seq(vec![
        Effect::Untap(what.clone()),
        Effect::RemoveFromCombat(what),
    ]))
}

/// "Target creature that player controls" for a trigger on this creature
/// dealing combat damage to a player.
pub fn creature_that_player_controls() -> TargetSpec {
    TargetSpec::object(ObjectFilter::creature().triggering_player_controls())
}
