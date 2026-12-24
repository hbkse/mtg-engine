use crate::helpers::*;
use crate::ids::ATLAS_SIZABLE_STOOGE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Atlas, Sizable Stooge: Reach (This creature can block creatures with flying.)
// Whenever Atlas attacks or blocks, you gain 1 life for each creature you control with power 4 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ATLAS_SIZABLE_STOOGE,
        "Atlas, Sizable Stooge",
        "{2}{B/G}{B/G}",
        &["Human", "Villain"],
        5,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_attacks(),
                Trigger::Blocks {
                    what: ObjectFilter::attached_self(),
                    each_creature: false,
                    blocked: None,
                },
            ]),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: count(creatures_you_control().min_power(4)),
            },
        )
        .with_text("Whenever Atlas attacks or blocks, you gain 1 life for each creature you control with power 4 or greater."),
    )
}
