use crate::helpers::*;
use crate::ids::SPARRING_DUMMY;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Sparring Dummy: Defender
// {T}: Mill a card. You may put a land card milled this way into your hand. You gain 2 life if a Lesson card is milled this way. (To mill a card, put the top card of your library into your graveyard.)
pub fn card() -> CardDefinition {
    let milled = || ObjectFilter::in_zone(FilterZone::Any).among(Objects::named("milled"));
    CardDefinition::creature(
        SPARRING_DUMMY,
        "Sparring Dummy",
        "{1}{G}",
        &["Scarecrow"],
        1,
        3,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Defender])
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(1),
                }.named("milled"),
                // Checked before the land may leave: no card is both, so
                // the order doesn't change the outcome.
                Effect::when(
                    one_exists(milled().subtype("Lesson")),
                    Effect::gain_life(2),
                ),
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: milled().with_type(CardType::Land),
                    count: Amount::Fixed(1),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: true,
                    together: vec![],
                }.named("chosen"),
                Effect::ReturnToHand(Objects::named("chosen")),
            ]),
        )
        .with_text("{T}: Mill a card. You may put a land card milled this way into your hand. You gain 2 life if a Lesson card is milled this way."),
    )
}
