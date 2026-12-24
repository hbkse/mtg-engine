use crate::helpers::*;
use crate::ids::OJER_AXONIL_DEEPEST_MIGHT_TEMPLE_OF_POWER;
use mtg_engine_core::ability::{Ability, Instead, Keyword, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Ojer Axonil, Deepest Might: Trample
// If a red source you control would deal an amount of noncombat damage less than Ojer Axonil's power to an opponent, that source deals damage equal to Ojer Axonil's power instead.
// When Ojer Axonil dies, return it to the battlefield tapped and transformed under its owner's control.
// // Temple of Power: (Transforms from Ojer Axonil, Deepest Might.)
// {T}: Add {R}.
// {2}{R}, {T}: Transform this land. Activate only if red sources you controlled dealt 4 or more noncombat damage this turn and only as a sorcery.
pub fn card() -> CardDefinition {
    let red_source = || ObjectFilter::in_zone(FilterZone::Any).color(Color::Red);
    CardDefinition::creature(
        OJER_AXONIL_DEEPEST_MIGHT_TEMPLE_OF_POWER,
        "Ojer Axonil, Deepest Might",
        "{2}{R}{R}",
        &["God"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample])
    // Rule 614.1a: compared once, as the damage would be dealt.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::DamageDealt {
            source: red_source().you_control(),
            opponents_only: false,
            combat: Some(false),
            to: None,
            to_player: Some(Who::Opponent),
        },
        instead: Instead::RaiseTo(Amount::Quantity {
            of: Objects::This,
            what: Quantity::Power,
        }),
    }))
    .with_ability(
        Ability::when_dies(
            Effect::put_onto_battlefield_transformed(Objects::This, PlayerRef::OwnerOfThis, None)
                .tapped(),
        )
        .with_text("When Ojer Axonil dies, return it to the battlefield tapped and transformed under its owner's control."),
    )
    .with_back_face(
        CardDefinition::land(OJER_AXONIL_DEEPEST_MIGHT_TEMPLE_OF_POWER, "Temple of Power")
            .with_ability(Ability::tap_for_mana(ManaType::Red))
            .with_ability(temple_transform(
                "{2}{R}",
                // Rules 700.1 / 603.10: each source judged as it dealt the
                // damage, controlled by you then.
                Condition::AmountAtLeast {
                    amount: Amount::SumEvents {
                        event: EventFilter::new(EventKind::DamageDealt)
                            .with(EventPredicate::Combat(false))
                            .with(EventPredicate::SourceControlledThen(Who::You))
                            .source(red_source()),
                        window: Window::ThisTurn,
                    },
                    n: 4,
                },
                "{2}{R}, {T}: Transform this land. Activate only if red sources you controlled dealt 4 or more noncombat damage this turn and only as a sorcery.",
            )),
    )
}
