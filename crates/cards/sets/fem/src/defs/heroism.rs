use crate::helpers::*;
use crate::ids::HEROISM;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Heroism: Sacrifice a white creature: For each attacking red creature, prevent all combat damage that would be dealt by that creature this turn unless its controller pays {2}{R}.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HEROISM, "Heroism", "{2}{W}").with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(
                ObjectFilter::creature().color(Color::White).you_control(),
            )],
            vec![],
            Effect::ForEachObject {
                what: Objects::Matching(ObjectFilter::creature().color(Color::Red).attacking()),
                effect: Box::new(Effect::PayOrElse {
                    payer: PlayerRef::ItsController,
                    cost: ResolutionCost::Mana {
                        mana: cost("{2}{R}"),
                        life: 0,
                    },
                    then: None,
                    otherwise: Some(Box::new(
                        DamageShield::dealt_by(Objects::Affected).combat().effect(),
                    )),
                }),
            },
        )
        .with_text("Sacrifice a white creature: For each attacking red creature, prevent all combat damage that would be dealt by that creature this turn unless its controller pays {2}{R}."),
    )
}
