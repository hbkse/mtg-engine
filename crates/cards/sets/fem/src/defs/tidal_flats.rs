use crate::helpers::*;
use crate::ids::TIDAL_FLATS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Tidal Flats: {U}{U}: For each attacking creature without flying, its controller may pay {1}. If that player doesn't, creatures you control blocking that creature gain first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TIDAL_FLATS, "Tidal Flats", "{U}").with_ability(
        Ability::activated(
            vec![mana("{U}{U}")],
            vec![],
            Effect::ForEachObject {
                what: Objects::Matching(
                    ObjectFilter::creature()
                        .attacking()
                        .without_keyword(Keyword::Flying),
                ),
                effect: Box::new(Effect::PayOrElse {
                    payer: PlayerRef::ItsController,
                    cost: ResolutionCost::Mana {
                        mana: cost("{1}"),
                        life: 0,
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::gain_keyword(
                        Objects::Matching(ObjectFilter::creature().you_control().blocking(
                            ObjectFilter::in_zone(FilterZone::Any).among(Objects::Affected),
                        )),
                        Keyword::FirstStrike,
                    ))),
                }),
            },
        )
        .with_text("{U}{U}: For each attacking creature without flying, its controller may pay {1}. If that player doesn't, creatures you control blocking that creature gain first strike until end of turn."),
    )
}
