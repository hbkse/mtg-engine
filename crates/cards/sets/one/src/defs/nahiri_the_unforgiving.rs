use crate::helpers::*;
use crate::ids::NAHIRI_THE_UNFORGIVING;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::{ContinuousEffectKind, DelayedAt};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Nahiri, the Unforgiving: Compleated ({R/W/P} can be paid with {R}, {W}, or 2 life. If life was paid, this planeswalker enters with two fewer loyalty counters.)
// +1: Until your next turn, up to one target creature attacks a player each combat if able.
// +1: Discard a card, then draw a card.
// 0: Exile target creature or Equipment card with mana value less than Nahiri's loyalty from your graveyard. Create a token that's a copy of it. That token gains haste. Exile it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    let loyalty = Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(CounterKind::Loyalty),
    };
    CardDefinition::planeswalker(
        NAHIRI_THE_UNFORGIVING,
        "Nahiri, the Unforgiving",
        "{1}{R}{R/W/P}{W}",
        "Nahiri",
        5,
    )
    .legendary()
    .with_ability(Ability::compleated())
    .with_ability(
        Ability::loyalty(
            1,
            vec![TargetSpec::creature().optional()],
            // Rule 508.1d: one requirement, obeyed only by attacking a
            // player (none when it can't attack one).
            Effect::UntilYourNextTurn(Box::new(Effect::restrict(
                Objects::Target(0),
                Restriction::AttacksPlayerIfAble(Who::Any),
            ))),
        )
        .with_text("+1: Until your next turn, up to one target creature attacks a player each combat if able."),
    )
    .with_ability(
        Ability::loyalty(1, vec![], Effect::seq(vec![discard(1), Effect::draw(1)]))
            .with_text("+1: Discard a card, then draw a card."),
    )
    .with_ability(
        Ability::loyalty(
            0,
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_control()
                    .any_of(vec![
                        any().with_type(CardType::Creature),
                        any().subtype("Equipment"),
                    ])
                    .max_mana_value_amount(Amount::Plus(Box::new(loyalty), -1)),
            )],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)),
                Effect::CreateTokenCopies {
                    attached_to: None,
                    tapped: false,
                    of: Objects::Target(0),
                    count: Amount::Fixed(1),
                    extra: vec![],
                    extra_subtypes: vec![],
                    player: None,
                    except: Default::default(),
}
                .named("created"),
                // "That token gains haste": an effect on it, not part of
                // its copiable values (707.9b), with no duration.
                Effect::Continuous {
                    what: Objects::named("created"),
                    kind: ContinuousEffectKind::GainAbility(Box::new(Ability::Keyword(
                        Keyword::Haste,
                    ))),
                    until_end_of_turn: false,
                },
                // Rule 603.7c.
                Effect::Delayed {
                    at: DelayedAt::NextEndStep,
                    effect: Box::new(Effect::exile(Objects::named("created"))),
                    targets: vec![],
                    this_turn: false,
                },
            ]),
        )
        .with_text("0: Exile target creature or Equipment card with mana value less than Nahiri's loyalty from your graveyard. Create a token that's a copy of it. That token gains haste. Exile it at the beginning of the next end step."),
    )
}
