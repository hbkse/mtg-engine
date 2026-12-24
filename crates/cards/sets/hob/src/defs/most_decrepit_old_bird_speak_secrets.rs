use crate::helpers::*;
use crate::ids::MOST_DECREPIT_OLD_BIRD_SPEAK_SECRETS;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Most Decrepit Old Bird: Flying
// Threshold — This creature gets +1/+1 as long as there are seven or more cards in your graveyard.
// // Speak Secrets: Mill four cards, then put an instant or sorcery card from among them into your hand. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOST_DECREPIT_OLD_BIRD_SPEAK_SECRETS,
        "Most Decrepit Old Bird",
        "{U}",
        &["Bird"],
        1,
        1,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::as_long_as(
        threshold(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
        },
    ))
    .with_adventure(
        CardDefinition::sorcery(
            MOST_DECREPIT_OLD_BIRD_SPEAK_SECRETS,
            "Speak Secrets",
            "{1}{U}",
        )
        .with_subtypes(&["Adventure"])
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(4),
                }
                .named("milled"),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Those(Objects::named("milled")),
                    filter: ObjectFilter::in_zone(FilterZone::Any).any_type(&[Instant, Sorcery]),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            ]),
        ),
    )
}
