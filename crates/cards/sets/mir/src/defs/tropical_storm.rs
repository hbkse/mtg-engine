use crate::ids::TROPICAL_STORM;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Tropical Storm: Tropical Storm deals X damage to each creature with flying and 1 additional damage to each blue creature.
pub fn card() -> CardDefinition {
    // One event: a blue creature with flying is dealt X and 1 more.
    let flying = || ObjectFilter::creature().with_keyword(Keyword::Flying);
    CardDefinition::sorcery(TROPICAL_STORM, "Tropical Storm", "{X}{G}").spell(
        vec![],
        Effect::damage_at_once(
            Objects::This,
            vec![
                (DamageTo::Each(flying().not_color(Color::Blue)), Amount::X),
                (
                    DamageTo::Each(flying().color(Color::Blue)),
                    Amount::Plus(Box::new(Amount::X), 1),
                ),
                (
                    DamageTo::Each(
                        ObjectFilter::creature()
                            .without_keyword(Keyword::Flying)
                            .color(Color::Blue),
                    ),
                    Amount::Fixed(1),
                ),
            ],
        ),
    )
}
