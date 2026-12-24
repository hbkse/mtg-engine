use crate::helpers::*;
use crate::ids::VINDICTIVE_FLAMESTOKER;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};

// Vindictive Flamestoker: Whenever you cast a noncreature spell, put an oil counter on this creature.
// {6}{R}, Sacrifice this creature: Discard your hand, then draw four cards. This ability costs {1} less to activate for each oil counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VINDICTIVE_FLAMESTOKER,
        "Vindictive Flamestoker",
        "{R}",
        &["Phyrexian", "Wizard"],
        1,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(noncreature_spell()),
            vec![],
            put_counters(Objects::This, oil(), 1),
        )
        .with_text("Whenever you cast a noncreature spell, put an oil counter on this creature."),
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            costs_less: Some(Amount::Quantity {
                of: Objects::This,
                what: Quantity::Counters(oil()),
            }),
            ..ActivatedAbility::new(
                vec![mana("{6}{R}"), Cost::SacrificeThis],
                vec![],
                Effect::seq(vec![
                    Effect::Discard {
                        player: PlayerRef::Controller,
                        count: None,
                    },
                    Effect::draw(4),
                ]),
            )
        })
        .with_text("{6}{R}, Sacrifice this creature: Discard your hand, then draw four cards. This ability costs {1} less to activate for each oil counter on this creature."),
    )
}
