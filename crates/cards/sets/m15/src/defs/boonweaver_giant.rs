use crate::ids::BOONWEAVER_GIANT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Boonweaver Giant: When this creature enters, you may search your graveyard, hand, and/or library for an Aura card and put it onto the battlefield attached to this creature. If you search your library this way, shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOONWEAVER_GIANT,
        "Boonweaver Giant",
        "{6}{W}",
        &["Giant", "Monk"],
        4,
        4,
    )
    .with_ability(
        Ability::when_enters(
            // Rules 608.2d, 701.23a: any of the three zones (or none: "you
            // may"); only a library searched is shuffled. Rule 303.4f: the
            // effect says what the Aura enchants.
            Effect::Optional {
                effect: Box::new(Effect::search_and_or(
                    vec![
                        CardSource::Graveyard,
                        CardSource::HandOf(PlayerRef::Controller),
                        CardSource::Library,
                    ],
                    |from| Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from,
                        filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Aura"),
                        min: 0,
                        max: 1,
                        destination: CardDestination::BattlefieldAttachedToSource,
                        rest: RestDestination::ShuffleLibrary,
                        together: vec![],
                    },
                )),
            },
        )
        .with_text("When this creature enters, you may search your graveyard, hand, and/or library for an Aura card and put it onto the battlefield attached to this creature. If you search your library this way, shuffle."),
    )
}
