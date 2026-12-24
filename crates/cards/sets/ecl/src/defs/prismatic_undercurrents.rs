use crate::helpers::*;
use crate::ids::PRISMATIC_UNDERCURRENTS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Prismatic Undercurrents: Vivid — When this enchantment enters, search your library for up to X basic land cards, where X is the number of colors among permanents you control. Reveal those cards, put them into your hand, then shuffle.
// You may play an additional land on each of your turns.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PRISMATIC_UNDERCURRENTS, "Prismatic Undercurrents", "{3}{G}")
        .with_ability(
            Ability::when_enters(Effect::Search {
                shuffle: true,
                filter: ObjectFilter::basic_land_card_in_library(),
                max: vivid(),
                together: vec![],
                destination: CardDestination::Hand,
            })
            .with_text("Vivid — When this enchantment enters, search your library for up to X basic land cards, where X is the number of colors among permanents you control. Reveal those cards, put them into your hand, then shuffle."),
        )
        .with_ability(Ability::Static(StaticAbility::AdditionalLand))
}
