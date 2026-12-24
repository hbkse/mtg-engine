use crate::helpers::*;
use crate::ids::MARSHLAND_BLOODCASTER;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Flying, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Marshland Bloodcaster: Flying
// {1}{B}, {T}: Rather than pay the mana cost of the next spell you cast this turn, you may pay life equal to that spell's mana value.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARSHLAND_BLOODCASTER,
        "Marshland Bloodcaster",
        "{4}{B}",
        &["Vampire", "Warlock"],
        3,
        5,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{B}"), Cost::Tap],
            vec![],
            // Rules 118.9 / 611.2f: offered for the next spell, whichever
            // way it's then cast.
            Effect::NextSpellThisTurn {
                spells: ObjectFilter::spell(),
                ability: Box::new(Ability::Static(StaticAbility::SpellAlternativeCost {
                    spells: ObjectFilter::in_zone(FilterZone::Any),
                    cost: ManaCost::default(),
                    once_each_turn: false,
                    casters: Who::You,
                    x_is: None,
                    other: vec![Cost::PayLifeAmount(Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::ManaValue,
                    })],
                    as_though_flash: false,
                })),
            },
        )
        .with_text("{1}{B}, {T}: Rather than pay the mana cost of the next spell you cast this turn, you may pay life equal to that spell's mana value."),
    )
}
