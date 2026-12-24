use crate::helpers::*;
use crate::ids::RELENTLESS_X_ATM092;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Relentless X-ATM092: This creature can't be blocked except by three or more creatures.
// {8}: Return this card from your graveyard to the battlefield tapped with a finality counter on it. (If a creature with a finality counter on it would die, exile it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RELENTLESS_X_ATM092,
        "Relentless X-ATM092",
        "{6}",
        &["Robot", "Spider"],
        6,
        5,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::MinBlockers(3),
    }))
    .with_ability(graveyard_ability(
        vec![mana("{8}")],
        Effect::PutOntoBattlefield {
            what: Objects::This,
            owner_controls: false,
            under: None,
            attached_to: None,
            tapped: true,
            counters: vec![(CounterKind::finality(), Amount::Fixed(1))],
        },
        None,
        "{8}: Return this card from your graveyard to the battlefield tapped with a finality counter on it.",
    ))
}
