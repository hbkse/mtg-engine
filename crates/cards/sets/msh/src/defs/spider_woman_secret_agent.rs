use crate::ids::SPIDER_WOMAN_SECRET_AGENT;
use mtg_engine_core::ability::{Ability, Keyword::Flash, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects};
use mtg_engine_core::target::TargetSpec;

// Spider-Woman, Secret Agent: Flash
// When Spider-Woman enters, tap target creature an opponent controls. That creature can't become untapped for as long as you control Spider-Woman.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPIDER_WOMAN_SECRET_AGENT,
        "Spider-Woman, Secret Agent",
        "{3}{W/U}",
        &["Spider", "Human", "Spy", "Hero"],
        1,
        4,
    )
    .legendary()
    .with_keywords(&[Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().opponent_controls()],
            Effect::seq(vec![
                Effect::Tap(Objects::Target(0)),
                // Rule 611.2b: the effect lasts while you control her.
                Effect::ForAsLongAs {
                    condition: ForAsLongAs::YouControlSource,
                    effect: Box::new(Effect::restrict(
                        Objects::Target(0),
                        Restriction::CantBecomeUntapped,
                    )),
                },
            ]),
        )
        .with_text("When Spider-Woman enters, tap target creature an opponent controls. That creature can't become untapped for as long as you control Spider-Woman."),
    )
}
