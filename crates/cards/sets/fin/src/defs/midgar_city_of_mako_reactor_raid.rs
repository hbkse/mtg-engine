use crate::helpers::*;
use crate::ids::MIDGAR_CITY_OF_MAKO_REACTOR_RAID;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::ManaType;

// Midgar, City of Mako: This land enters tapped.
// {T}: Add {B}.
// // Reactor Raid: You may sacrifice an artifact or creature. If you do, draw two cards. (Then exile this card. You may play the land later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::land(MIDGAR_CITY_OF_MAKO_REACTOR_RAID, "Midgar, City of Mako")
        .with_subtypes(&["Town"])
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(ManaType::Black))
        .with_adventure(
            CardDefinition::sorcery(MIDGAR_CITY_OF_MAKO_REACTOR_RAID, "Reactor Raid", "{2}{B}")
                .with_subtypes(&["Adventure"])
                .spell(
                    vec![],
                    Effect::PayOrElse {
                        payer: PlayerRef::Controller,
                        cost: ResolutionCost::Sacrifice {
                            filter: artifact_or_creature().you_control(),
                        },
                        then: Some(Box::new(Effect::draw(2))),
                        otherwise: None,
                    },
                ),
        )
}
