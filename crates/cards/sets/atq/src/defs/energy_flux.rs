use crate::helpers::cost;
use crate::ids::ENERGY_FLUX;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Energy Flux: All artifacts have "At the beginning of your upkeep, sacrifice this artifact unless you pay {2}."
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ENERGY_FLUX, "Energy Flux", "{2}{U}").with_ability(Ability::Static(
        StaticAbility::GrantAbility {
            filter: ObjectFilter::permanent().with_type(CardType::Artifact),
            ability: Box::new(
                Ability::triggered(
                    Trigger::your_upkeep(),
                    vec![],
                    Effect::PayOrElse {
                        payer: PlayerRef::Controller,
                        cost: ResolutionCost::Mana {
                            mana: cost("{2}"),
                            life: 0,
                        },
                        then: None,
                        otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
                    },
                )
                .with_text(
                    "At the beginning of your upkeep, sacrifice this artifact unless you pay {2}.",
                ),
            ),
        },
    ))
}
