use crate::helpers::*;
use crate::ids::ENDREK_SAHR_MASTER_BREEDER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Endrek Sahr, Master Breeder: Whenever you cast a creature spell, create X 1/1 black Thrull creature tokens, where X is that spell's mana value.
// When you control seven or more Thrulls, sacrifice Endrek Sahr.
pub fn card() -> CardDefinition {
    // No Scryfall counterpart is fetched for this 1/1 token: defined inline.
    let thrull = CardDefinition::creature_token("Thrull", &[Color::Black], &["Thrull"], 1, 1);
    CardDefinition::creature(
        ENDREK_SAHR_MASTER_BREEDER,
        "Endrek Sahr, Master Breeder",
        "{4}{B}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().with_type(CardType::Creature)),
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                thrull,
                Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::ManaValue,
                },
            ),
        )
        .with_text("Whenever you cast a creature spell, create X 1/1 black Thrull creature tokens, where X is that spell's mana value."),
    )
    .with_ability(
        // A state trigger (603.8); Rule 109.2: any Thrull permanent.
        Ability::triggered(
            Trigger::State(control_at_least(
                ObjectFilter::permanent().subtype("Thrull"),
                7,
            )),
            vec![],
            Effect::sacrifice(Objects::This),
        )
        .with_text("When you control seven or more Thrulls, sacrifice Endrek Sahr."),
    )
}
