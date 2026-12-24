use crate::helpers::*;
use crate::ids::JHOIRA_AGELESS_INNOVATOR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, Quantity, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Jhoira, Ageless Innovator: {T}: Put two ingenuity counters on Jhoira, then you may put an artifact card with mana value X or less from your hand onto the battlefield, where X is the number of ingenuity counters on Jhoira.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JHOIRA_AGELESS_INNOVATOR,
        "Jhoira, Ageless Innovator",
        "{U}{R}",
        &["Human", "Artificer"],
        2,
        3,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::seq(vec![
                put_counters(Objects::This, named("ingenuity"), 2),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Controller),
                    filter: ObjectFilter::card_in_hand()
                        .with_type(CardType::Artifact)
                        .max_mana_value_amount(Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Counters(named("ingenuity")),
                        }),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            ]),
        )
        .with_text("{T}: Put two ingenuity counters on Jhoira, then you may put an artifact card with mana value X or less from your hand onto the battlefield, where X is the number of ingenuity counters on Jhoira."),
    )
}
