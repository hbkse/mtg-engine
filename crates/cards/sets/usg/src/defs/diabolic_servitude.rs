use crate::ids::DIABOLIC_SERVITUDE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Diabolic Servitude: When this enchantment enters, return target creature card from your graveyard to the battlefield. When the creature put onto the battlefield with this enchantment dies, exile it and return this enchantment to its owner's hand. When this enchantment leaves the battlefield, exile the creature put onto the battlefield with this enchantment.
// Rule 607.2c: the last two abilities are linked to the first.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DIABOLIC_SERVITUDE, "Diabolic Servitude", "{3}{B}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![mtg_engine_core::target::TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .with_type(CardType::Creature)
                        .you_control(),
                )],
                Effect::seq(vec![
                    Effect::PutOntoBattlefield {
                        what: Objects::Target(0),
                        owner_controls: false,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    }.named("entered"),
                    Effect::Link(Objects::named("entered")),
                ]),
            )
            .with_text("When this enchantment enters, return target creature card from your graveyard to the battlefield."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::creature().linked_to_source()),
                vec![],
                Effect::seq(vec![
                    Effect::exile(Objects::Triggering),
                    Effect::ReturnToHand(Objects::This),
                ]),
            )
            .with_text("When the creature put onto the battlefield with this enchantment dies, exile it and return this enchantment to its owner's hand."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_leaves(),
                vec![],
                Effect::exile(Objects::LinkedToThis),
            )
            .with_text("When this enchantment leaves the battlefield, exile the creature put onto the battlefield with this enchantment."),
        )
}
