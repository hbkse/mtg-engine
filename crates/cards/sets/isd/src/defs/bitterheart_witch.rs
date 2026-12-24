use crate::ids::BITTERHEART_WITCH;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Bitterheart Witch: Deathtouch
// When this creature dies, you may search your library for a Curse card, put it onto the battlefield attached to target player, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BITTERHEART_WITCH,
        "Bitterheart Witch",
        "{4}{B}",
        &["Human", "Shaman"],
        1,
        2,
    )
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::player()],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::Search {
                        shuffle: true,
                        filter: ObjectFilter::card_in_library().subtype("Curse"),
                        max: Amount::Fixed(1),
                        together: vec![],
                        destination: CardDestination::Stay,
                    }.named("found"),
                    // Rules 303.4f / 702.5d: not cast, and it doesn't target.
                    Effect::put_onto_battlefield_attached_to_player(
                        Objects::named("found"),
                        PlayerRef::Target(0),
                    ),
                ])),
            },
        )
        .with_text("When this creature dies, you may search your library for a Curse card, put it onto the battlefield attached to target player, then shuffle."),
    )
}
