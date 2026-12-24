use crate::helpers::*;
use crate::ids::GIDEONS_BATTLE_CRY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Gideon's Battle Cry: Put a +1/+1 counter on each creature you control. You may search your library and/or graveyard for a card named Gideon, the Oathsworn, reveal it, and put it into your hand. If you search your library this way, shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GIDEONS_BATTLE_CRY, "Gideon's Battle Cry", "{2}{W}{W}").spell(
        vec![],
        Effect::seq(vec![
            plus_one_counter(Objects::Matching(creatures_you_control())),
            Effect::Optional {
                effect: Box::new(Effect::search_and_or(
                    vec![CardSource::Library, CardSource::Graveyard],
                    |from| Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from,
                        filter: ObjectFilter::in_zone(FilterZone::Any)
                            .named("Gideon, the Oathsworn"),
                        min: 0,
                        max: 1,
                        destination: CardDestination::Hand,
                        rest: RestDestination::ShuffleLibrary,
                        together: vec![],
                    },
                )),
            },
        ]),
    )
}
