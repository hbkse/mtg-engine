use crate::helpers::ice_age::upkeep_or_sacrifice;
use crate::helpers::*;
use crate::ids::NATURES_WRATH;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Nature's Wrath: At the beginning of your upkeep, sacrifice this enchantment unless you pay {G}.
// Whenever a player puts an Island or blue permanent onto the battlefield, that player sacrifices an Island or blue permanent of their choice.
// Whenever a player puts a Swamp or black permanent onto the battlefield, that player sacrifices a Swamp or black permanent of their choice.
pub fn card() -> CardDefinition {
    let either = |land: &str, color: Color| {
        ObjectFilter::permanent().any_of(vec![
            ObjectFilter::permanent().subtype(land),
            ObjectFilter::permanent().color(color),
        ])
    };
    let whenever = |land: &str, color: Color| {
        Ability::triggered(
            Trigger::On(EventFilter::puts_onto_battlefield(
                Who::Any,
                either(land, color),
            )),
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::Triggering,
                filter: either(land, color),
                count: Amount::Fixed(1),
            },
        )
    };
    CardDefinition::enchantment(NATURES_WRATH,"Nature's Wrath","{4}{G}{G}")
.with_ability(upkeep_or_sacrifice("{G}").with_text("At the beginning of your upkeep, sacrifice this enchantment unless you pay {G}."))
.with_ability(whenever("Island", Color::Blue).with_text("Whenever a player puts an Island or blue permanent onto the battlefield, that player sacrifices an Island or blue permanent of their choice."))
.with_ability(whenever("Swamp", Color::Black).with_text("Whenever a player puts a Swamp or black permanent onto the battlefield, that player sacrifices a Swamp or black permanent of their choice."))
}
