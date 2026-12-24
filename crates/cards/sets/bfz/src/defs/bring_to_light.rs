use crate::helpers::*;
use crate::ids::BRING_TO_LIGHT;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Bring to Light: Converge — Search your library for a creature, instant, or sorcery card with mana value less than or equal to the number of colors of mana spent to cast this spell, exile that card, then shuffle. You may cast that card without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BRING_TO_LIGHT, "Bring to Light", "{3}{G}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Search {
                shuffle: true,
                filter: ObjectFilter::card_in_library()
                    .any_type(&[CardType::Creature, CardType::Instant, CardType::Sorcery])
                    .max_mana_value_amount(colors_spent()),
                max: Amount::Fixed(1),
                together: vec![],
                destination: CardDestination::Exile,
            }
            .named("found"),
            Effect::may_cast(Objects::named("found"), true),
        ]),
    )
}
