use crate::ids::SHIMIAN_SPECTER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter, SharedQuality};

// Shimian Specter: Flying
// Whenever this creature deals combat damage to a player, that player reveals their hand. You choose a nonland card from it. Search that player's graveyard, hand, and library for all cards with the same name as that card and exile them. Then that player shuffles.
pub fn card() -> CardDefinition {
    let that_player = || PlayerRef::Triggering;
    CardDefinition::creature(
        SHIMIAN_SPECTER,
        "Shimian Specter",
        "{2}{B}{B}",
        &["Specter"],
        2,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::seq(vec![
                // Rule 701.20a: the hand is revealed; the chosen card stays.
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(that_player()),
                    filter: ObjectFilter::card_in_hand().not_type(CardType::Land),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Stay,
                    rest: RestDestination::Stay,
                    together: vec![],
                }.named("taken"),
                // Rule 701.23b: a graveyard is a public zone, so every card
                // sharing the name (201.2) there is found and exiled.
                Effect::exile(Objects::Matching(
                    ObjectFilter::card_in_graveyard()
                        .owned_by(ControllerFilter::TriggeringPlayer)
                        .shares(
                            SharedQuality::Name,
                            ObjectFilter::in_zone(FilterZone::Any).among(Objects::named("taken")),
                        ),
                )),
                // Rule 701.23b: a search of the hand and library (hidden
                // zones) may fail to find some of them.
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Several(vec![
                        CardSource::HandOf(that_player()),
                        CardSource::LibraryOf(that_player()),
                    ]),
                    filter: ObjectFilter::in_zone(FilterZone::Any).shares(
                        SharedQuality::Name,
                        ObjectFilter::in_zone(FilterZone::Any).among(Objects::named("taken")),
                    ),
                    min: 0,
                    max: u32::MAX,
                    destination: CardDestination::Exile,
                    rest: RestDestination::ShuffleLibrary,
                    together: vec![],
                },
            ]),
        )
        .with_text("Whenever this creature deals combat damage to a player, that player reveals their hand. You choose a nonland card from it. Search that player's graveyard, hand, and library for all cards with the same name as that card and exile them. Then that player shuffles."),
    )
}
