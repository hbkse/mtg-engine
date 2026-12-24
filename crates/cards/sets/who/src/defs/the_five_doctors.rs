use crate::ids::THE_FIVE_DOCTORS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// The Five Doctors: Kicker {5} (You may pay an additional {5} as you cast this spell.)
// Search your library and/or graveyard for up to five Doctor cards, reveal them, and put them into your hand. If you search your library this way, shuffle. If this spell was kicked, put those cards onto the battlefield instead of putting them into your hand.
pub fn card() -> CardDefinition {
    // Rules 608.2d / 701.23a: the library, the graveyard or both; only a
    // library searched is shuffled.
    let find = |destination: CardDestination| {
        Effect::search_and_or(vec![CardSource::Library, CardSource::Graveyard], |from| {
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from,
                filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Doctor"),
                min: 0,
                max: 5,
                destination,
                rest: RestDestination::ShuffleLibrary,
                together: vec![],
            }
        })
    };
    CardDefinition::sorcery(THE_FIVE_DOCTORS, "The Five Doctors", "{5}{G}")
        .with_ability(Ability::kicker("{5}"))
        .spell(
            vec![],
            Effect::if_else(
                Condition::Kicked,
                find(CardDestination::Battlefield),
                find(CardDestination::Hand),
            ),
        )
}
