use crate::helpers::*;
use crate::ids::AURA_FLUX;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Aura Flux: Other enchantments have "At the beginning of your upkeep, sacrifice this enchantment unless you pay {2}."
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(AURA_FLUX, "Aura Flux", "{2}{U}")
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::permanent()
            .with_type(CardType::Enchantment)
            .other(),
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
                "At the beginning of your upkeep, sacrifice this enchantment unless you pay {2}.",
            ),
        ),
    }))
}
