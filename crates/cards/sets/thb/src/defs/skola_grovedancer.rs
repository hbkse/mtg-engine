use crate::helpers::*;
use crate::ids::SKOLA_GROVEDANCER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Skola Grovedancer: Whenever a land card is put into your graveyard from anywhere, you gain 1 life.
// {2}{G}: Mill a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKOLA_GROVEDANCER,
        "Skola Grovedancer",
        "{1}{G}",
        &["Satyr", "Druid"],
        2,
        2,
    )
    .also_type(CardType::Enchantment)
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::ZoneChange)
                    .with(EventPredicate::To(FilterZone::Graveyard))
                    .object(
                        ObjectFilter::in_zone(FilterZone::Any)
                            .represented_by_card()
                            .with_type(CardType::Land)
                            .you_own(),
                    ),
            ),
            vec![],
            Effect::gain_life(1),
        )
        .with_text(
            "Whenever a land card is put into your graveyard from anywhere, you gain 1 life.",
        ),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{G}")],
            vec![],
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(1),
            },
        )
        .with_text("{2}{G}: Mill a card."),
    )
}
