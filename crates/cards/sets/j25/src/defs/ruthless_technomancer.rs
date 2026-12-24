use crate::helpers::*;
use crate::ids::RUTHLESS_TECHNOMANCER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ruthless Technomancer: When this creature enters, you may sacrifice another creature you control. If you do, create a number of Treasure tokens equal to that creature's power. (They're artifacts with "{T}, Sacrifice this token: Add one mana of any color.")
// {2}{B}, Sacrifice X artifacts: Return target creature card with power X or less from your graveyard to the battlefield. X can't be 0.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RUTHLESS_TECHNOMANCER,
        "Ruthless Technomancer",
        "{3}{B}",
        &["Human", "Wizard"],
        2,
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Sacrifice {
                filter: creatures_you_control().other(),
            },
            // The sacrificed creature's power as it last existed (608.2h).
            then: Some(Box::new(Effect::create_tokens_for(
                PlayerRef::Controller,
                token("neo", token_ids::TREASURE),
                Amount::Quantity {
                    of: Objects::named("paid"),
                    what: Quantity::Power,
                },
            ))),
            otherwise: None,
        })
        .with_text("When this creature enters, you may sacrifice another creature you control. If you do, create a number of Treasure tokens equal to that creature's power."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}{B}"),
                Cost::SacrificeX(ObjectFilter::permanent().with_type(CardType::Artifact)),
            ],
            vec![TargetSpec::object(
                creature_card_in_your_graveyard().max_power_amount(Amount::X),
            )],
            Effect::put_onto_battlefield(Objects::Target(0)),
        )
        .x_at_least(1)
        .with_text("{2}{B}, Sacrifice X artifacts: Return target creature card with power X or less from your graveyard to the battlefield. X can't be 0."),
    )
}
