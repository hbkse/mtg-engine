use crate::helpers::*;
use crate::ids::SANCTUM_OF_ALL;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Sanctum of All: At the beginning of your upkeep, you may search your library and/or graveyard for a Shrine card and put it onto the battlefield. If you search your library this way, shuffle.
// If a triggered ability of another Shrine you control triggers while you control six or more Shrines, that ability triggers an additional time.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SANCTUM_OF_ALL, "Sanctum of All", "{W}{U}{B}{R}{G}")
        .legendary()
        .with_subtypes(&["Shrine"])
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::Optional {
                    // Rules 608.2d, 701.23a: the library, the graveyard or
                    // both; only a library searched is shuffled.
                    effect: Box::new(Effect::search_and_or(
                        vec![CardSource::Library, CardSource::Graveyard],
                        |from| Effect::ChooseCards {
                            chooser: PlayerRef::Controller,
                            from,
                            filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Shrine"),
                            min: 0,
                            max: 1,
                            destination: CardDestination::Battlefield,
                            rest: RestDestination::ShuffleLibrary,
                            together: vec![],
                        },
                    )),
                },
            )
            .with_text("At the beginning of your upkeep, you may search your library and/or graveyard for a Shrine card and put it onto the battlefield. If you search your library this way, shuffle."),
        )
        // Rule 603.2d, judged as the ability triggers.
        .with_ability(self_static(
            control_at_least(shrines(), 6),
            StaticAbility::TriggersAdditionalTime {
                sources: shrines().other(),
                cause: None,
            },
        ))
}
