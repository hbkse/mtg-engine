use crate::ids::KAERVEKS_HEX;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Kaervek's Hex: Kaervek's Hex deals 1 damage to each nonblack creature and an additional 1 damage to each green creature.
pub fn card() -> CardDefinition {
    // One event: a green creature that isn't black is dealt 1 and 1 more.
    let green = || ObjectFilter::creature().color(Color::Green);
    CardDefinition::sorcery(KAERVEKS_HEX, "Kaervek's Hex", "{3}{B}").spell(
        vec![],
        Effect::damage_at_once(
            Objects::This,
            vec![
                (
                    DamageTo::Each(
                        ObjectFilter::creature()
                            .not_color(Color::Black)
                            .not_color(Color::Green),
                    ),
                    Amount::Fixed(1),
                ),
                (
                    DamageTo::Each(green().not_color(Color::Black)),
                    Amount::Fixed(2),
                ),
                (
                    DamageTo::Each(green().with(Predicate::Color(vec![Color::Black]))),
                    Amount::Fixed(1),
                ),
            ],
        ),
    )
}
