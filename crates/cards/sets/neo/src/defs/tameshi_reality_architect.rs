use crate::helpers::*;
use crate::ids::TAMESHI_REALITY_ARCHITECT;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Tameshi, Reality Architect: Whenever one or more noncreature permanents are returned to hand, draw a card. This ability triggers only once each turn.
// {X}{W}, Return a land you control to its owner's hand: Return target artifact or enchantment card with mana value X or less from your graveyard to the battlefield. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TAMESHI_REALITY_ARCHITECT,
        "Tameshi, Reality Architect",
        "{2}{U}",
        &["Moonfolk", "Wizard"],
        2,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered_once_per_turn(
            // Rules 603.2c, 603.10a: one or more, as they leave the battlefield.
            Trigger::OneOrMore(
                EventFilter::new(EventKind::ZoneChange)
                    .from(FilterZone::Battlefield)
                    .to(FilterZone::Hand)
                    .object(ObjectFilter::permanent().not_type(CardType::Creature)),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever one or more noncreature permanents are returned to hand, draw a card. This ability triggers only once each turn."),
    )
    .with_ability(
        Ability::activated_sorcery(
            vec![
                mana("{X}{W}"),
                Cost::return_permanent(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                ),
            ],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .any_type(&[CardType::Artifact, CardType::Enchantment])
                    .you_control()
                    .max_mana_value_amount(Amount::X),
            )],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                tapped: false,
                counters: vec![],
                under: None,
                attached_to: None,
            },
        )
        .with_text("{X}{W}, Return a land you control to its owner's hand: Return target artifact or enchantment card with mana value X or less from your graveyard to the battlefield. Activate only as a sorcery."),
    )
}
