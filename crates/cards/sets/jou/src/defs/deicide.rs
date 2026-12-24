use crate::ids::DEICIDE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter, SharedQuality, TargetSpec};

// Deicide: Exile target enchantment. If the exiled card is a God card, search its controller's graveyard, hand, and library for any number of cards with the same name as that card and exile them. Then that player shuffles.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DEICIDE, "Deicide", "{1}{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Enchantment),
        )],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)).named("exiled"),
            // The card in exile is what's looked at (ruling), not the
            // permanent: a God that isn't a creature has lost the type
            // God on the battlefield (205.3d).
            Effect::when(
                Condition::Matches {
                    what: Objects::named("exiled"),
                    filter: ObjectFilter::card_in_exile().subtype("God"),
                },
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Several(vec![
                        CardSource::GraveyardOf(PlayerRef::ControllerOfTarget(0)),
                        CardSource::HandOf(PlayerRef::ControllerOfTarget(0)),
                        CardSource::LibraryOf(PlayerRef::ControllerOfTarget(0)),
                    ]),
                    filter: ObjectFilter::in_zone(FilterZone::Any).shares(
                        SharedQuality::Name,
                        ObjectFilter::card_in_exile().among(Objects::named("exiled")),
                    ),
                    min: 0,
                    max: u32::MAX,
                    destination: CardDestination::Exile,
                    rest: RestDestination::ShuffleLibrary,
                    together: vec![],
                },
            ),
        ]),
    )
}
