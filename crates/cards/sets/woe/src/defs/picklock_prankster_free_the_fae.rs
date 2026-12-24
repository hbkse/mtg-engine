use crate::ids::PICKLOCK_PRANKSTER_FREE_THE_FAE;
use mtg_engine_core::ability::Keyword::{Flying, Vigilance};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Picklock Prankster: Flying, vigilance
// // Free the Fae: Mill four cards. Then put an instant, sorcery, or Faerie card from among the milled cards into your hand. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    CardDefinition::creature(
        PICKLOCK_PRANKSTER_FREE_THE_FAE,
        "Picklock Prankster",
        "{1}{U}",
        &["Faerie", "Rogue"],
        1,
        3,
    )
    .with_keywords(&[Flying, Vigilance])
    .with_adventure(
        CardDefinition::instant(PICKLOCK_PRANKSTER_FREE_THE_FAE, "Free the Fae", "{1}{U}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![],
                Effect::seq(vec![
                    // Rule 701.17a: the milled cards are the ones just moved.
                    Effect::Mill {
                        player: PlayerRef::Controller,
                        count: Amount::Fixed(4),
                    }
                    .named("milled"),
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::Those(Objects::named("milled")),
                        filter: ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                            any().any_type(&[CardType::Instant, CardType::Sorcery]),
                            any().subtype("Faerie"),
                        ]),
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
