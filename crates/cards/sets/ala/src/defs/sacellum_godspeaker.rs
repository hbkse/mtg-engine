use crate::helpers::*;
use crate::ids::SACELLUM_GODSPEAKER;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce, Objects, PlayerRef};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Sacellum Godspeaker: {T}: Reveal any number of creature cards with power 5 or greater from your hand. Add {G} for each card revealed this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SACELLUM_GODSPEAKER,
        "Sacellum Godspeaker",
        "{2}{G}",
        &["Elf", "Druid"],
        2,
        2,
    )
    // Rule 605.3b: a mana ability; the cards are named with its
    // activation (`AdditionalCost::ManaAbilityChoice`).
    .with_ability(mana_ability(
        vec![Cost::Tap],
        Effect::seq(vec![
            Effect::choose_any_number(
                PlayerRef::Controller,
                ObjectFilter::card_in_hand()
                    .you_control()
                    .with_type(CardType::Creature)
                    .min_power(5),
            )
            .named("chosen"),
            Effect::Reveal(Objects::named("chosen")).named("revealed"),
            Effect::produce(ManaProduce::Per {
                mana: ManaType::Green,
                filter: ObjectFilter::in_zone(FilterZone::Any).among(Objects::named("revealed")),
            }),
        ]),
    ))
}
