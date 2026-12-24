use crate::ids::RUNED_CROWN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Runed Crown: When this Equipment enters, you may search your library, hand, and/or graveyard for a Rune card and put it onto the battlefield attached to this Equipment. If you search your library this way, shuffle.
// Equipped creature gets +1/+1.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(RUNED_CROWN, "Runed Crown", "{3}", "{2}")
        .with_ability(
            Ability::when_enters(Effect::Optional {
                effect: Box::new(Effect::search_and_or(
                    vec![
                        CardSource::Library,
                        CardSource::HandOf(PlayerRef::Controller),
                        CardSource::Graveyard,
                    ],
                    |from| Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from,
                        filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Rune"),
                        min: 0,
                        max: 1,
                        destination: CardDestination::BattlefieldAttachedToSource,
                        rest: RestDestination::ShuffleLibrary,
                        together: vec![],
                    },
                )),
            })
            .with_text("When this Equipment enters, you may search your library, hand, and/or graveyard for a Rune card and put it onto the battlefield attached to this Equipment. If you search your library this way, shuffle."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
}
