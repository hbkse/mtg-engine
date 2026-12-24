use crate::ids::MYSTIC_FORGE;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate};

// Mystic Forge: You may look at the top card of your library any time.
// You may cast artifact spells and colorless spells from the top of your library.
// {T}, Pay 1 life: Exile the top card of your library.
pub fn card() -> CardDefinition {
    let top = || {
        ObjectFilter::card_in_library()
            .you_control()
            .top_of_library()
    };
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    // Rule 105.2c: a colorless object has no color.
    let colorless = Predicate::Not(Box::new(Predicate::Color(vec![
        Color::White,
        Color::Blue,
        Color::Black,
        Color::Red,
        Color::Green,
    ])));
    CardDefinition::artifact(MYSTIC_FORGE, "Mystic Forge", "{4}")
        .with_ability(Ability::Static(StaticAbility::MayLookAtTopOfLibrary))
        .with_ability(Ability::Static(StaticAbility::MayPlay {
            exiled_instead_of_graveyard: false,
            filter: top().any_of(vec![any().with_type(Artifact), any().with(colorless)]),
            cast_only: true,
            free: false,
            once_per_type: false,
            condition: None,
            additional_costs: vec![],
            life_for_mana_value: false,
        }))
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, Cost::PayLife(1)],
                vec![],
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(1)),
                }),
            )
            .with_text("{T}, Pay 1 life: Exile the top card of your library."),
        )
}
