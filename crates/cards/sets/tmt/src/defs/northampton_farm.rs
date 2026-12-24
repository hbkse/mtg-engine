use crate::helpers::*;
use crate::ids::NORTHAMPTON_FARM;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::mana::ManaType::*;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Northampton Farm: {T}: Add {C}.
// {1}, {T}: Exile target creature you own.
// {2}, {T}, Sacrifice this land: Return a creature card exiled with this land to the battlefield under your control. Return each other card exiled with this land to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::land(NORTHAMPTON_FARM, "Northampton Farm")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap],
                vec![TargetSpec::object(ObjectFilter::creature().you_own())],
                // Rule 607.2a: linked to the sacrifice ability below.
                Effect::ExileWithSource(Objects::Target(0)),
            )
            .with_text("{1}, {T}: Exile target creature you own."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::seq(vec![
                    Effect::choose_objects(
                        PlayerRef::Controller,
                        ObjectFilter::card_in_exile()
                            .with_type(CardType::Creature)
                            .exiled_with_source(),
                        1,
                    ).named("chosen"),
                    Effect::PutOntoBattlefield {
                        what: Objects::named("chosen"),
                        owner_controls: false,
                        tapped: false,
                        counters: vec![],
                        under: None,
                        attached_to: None,
                    },
                    Effect::ReturnToHand(Objects::ExiledWithThis),
                ]),
            )
            .with_text("{2}, {T}, Sacrifice this land: Return a creature card exiled with this land to the battlefield under your control. Return each other card exiled with this land to its owner's hand."),
        )
}
