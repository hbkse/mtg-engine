use crate::helpers::*;
use crate::ids::ONAKKE_OATHKEEPER;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Onakke Oathkeeper: Creatures can't attack planeswalkers you control unless their controller pays {1} for each creature they control that's attacking a planeswalker you control.
// {4}{W}{W}, Exile this card from your graveyard: Return target planeswalker card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ONAKKE_OATHKEEPER,
        "Onakke Oathkeeper",
        "{1}{W}",
        &["Ogre", "Spirit"],
        0,
        4,
    )
    // Rule 508.1h: a cost to attack your planeswalkers, not you.
    .with_ability(Ability::Static(
        StaticAbility::cost_to_attack(ObjectFilter::creature(), Who::You, cost("{1}"))
            .only_planeswalkers(),
    ))
    .with_ability(
        Ability::Activated(ActivatedAbility {
            from_graveyard: true,
            ..ActivatedAbility::new(
                vec![mana("{4}{W}{W}"), Cost::ExileThis],
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .with_type(CardType::Planeswalker),
                )],
                Effect::put_onto_battlefield(Objects::Target(0)),
            )
        })
        .with_text("{4}{W}{W}, Exile this card from your graveyard: Return target planeswalker card from your graveyard to the battlefield."),
    )
}
